/// This file is used to format the outgoing prompt.
/// It does so by providing the `string()` method which
/// can be used on the configuration struct provided by
/// ../configuration/settings.rs
use std::{
    fs::{self, DirEntry, ReadDir}, io,  path::PathBuf, process::exit,
};

use crate::modules::{configuration::{
    self,
    parse::coloring::{ColorParser, IntroColors, SysInfoColors},
    settings::{
        self, ClockSettings, ShowMemory},
}, prompt::systemclock::Uptime};

use super::systemclock;

// external imports.
use chrono::{self, DateTime, Local, Timelike};
use colored::Colorize;
use rand;
use sysinfo::{self, RefreshKind, System};

#[doc(hidden)]
/// This trait is the template method that we will use for printing
/// getting the string representation of what we want to output.
///
/// Instead of using the Display trait, it is preferable to create
/// our own method since we aren't going to be printing absolutely
/// everything.
pub trait MessagePrompt {
    /// Handles the printing format of any given prompt format.
    fn string(self) -> String;
}

/* These use static compilation to reduce the amount of
* checking done at runtime. */

// nix families
#[cfg(target_family = "unix")]
fn get_username() -> String {
    const USER:&str = "USER";
    match std::env::var(USER) {
        Ok(v) => v,
        Err(_) => "unknown".into(),
    }
}
// windows

#[cfg(target_family = "windows")]
fn get_username() -> String {
    const USER:&str = "USERNAME";
    match std::env::var(USER) {
        Ok(v) => v,
        Err(_) => "unknown".into(),
    }
}

fn welcome_user_at_host(colors: IntroColors) -> String {
    //! this function enumerates how to handle the welcome message's
    //! user@host.
    //!
    //! it will typically do a standard: user@host if "name" is undefined in the
    //! user's configuration file.
    let hostname: String = match System::host_name() {
        Some(v) => v,
        None => "unknown_host".into(),
    };
    format!(
        "{}{}{}",
        get_username().color(colors.username),
        "@".color(colors.at_sign),
        hostname.color(colors.hostname)
    )
}

impl MessagePrompt for settings::IntroMessage {
    fn string(self) -> String {
        let colors = self.parse_colors();
        let section_title_options = self.section_title_options();
        let section_colors = section_title_options.parse_colors();

        // returns based on whether there is a name defined in the configuration file or not.
        // otherwise, does the default: user@host!
        let string= match self.name() {
            Some(name) => format!(
                "{} {} {} {}",
                section_title_options
                    .left_border()
                    .color(section_colors.borders),
                self.custom_welcome().color(section_colors.text),
                name.color(colors.username),
                section_title_options
                    .right_border()
                    .color(section_colors.borders)
            ),

            None => format!(
                "{} {} {} {}\n",
                section_title_options
                    .left_border()
                    .color(section_colors.borders),
                self.custom_welcome().color(section_colors.text),
                welcome_user_at_host(colors),
                section_title_options
                    .right_border()
                    .color(section_colors.borders)
            ),
        };
        
        match section_title_options.background_color(){
            Some(v)=> if v.trim().to_lowercase().as_str() == "none" {
                string
            } else { 
                string.on_color(section_colors.background).to_string()
            },
            &None=> string,
        }
        
    }
}
/* prompt */

/// Max file size in Bytes. Set to 204800 B (200 KiB)
const MAX_FILE_SIZE: u64 = 1024 * 200;
fn convert_file_to_string(path: PathBuf) -> String {
    //! converts the input file over to a printable string

    // checks the file size, if it's over 200KiB
    // just prints to stderr and does nothing.
    let pathstring:String= path.clone().into_os_string().to_string_lossy().to_string();
    let metadata = match fs::metadata(&path) {
        Ok(v) => v,
        Err(e) => {
            let error_message = format!(
                "[{}]: failed to obtain metadata for the path: {pathstring}\nExits with err: {e}",
                "Error".red()
            );
            eprintln!("{error_message}");
            exit(1);
        }
    };
    // this might be configurable later, for now it's going to be a const.
    let (max_unit, human_maxsize)= make_human_readable(MAX_FILE_SIZE as f64);

    let filesize= metadata.len();
    let (filesize_unit, human_file_size)= make_human_readable(MAX_FILE_SIZE as f64);

    if filesize > MAX_FILE_SIZE {
        return format!("file ({pathstring}) is too large to display ({human_file_size:.2} {filesize_unit}>{human_maxsize:.2} {max_unit})");
    };
    // now we can try and read the file...
    match fs::read_to_string(&path) {
        Ok(v) => v,
        Err(e) => {
            let path:String= path.into_os_string().to_string_lossy().to_string();
            let error_message = format!(
                "[{}]: failed to open the path: {path}\nExits with err: {e}",
                "Error".red()
            );
            eprintln!("{error_message}");
            exit(1);
        }
    }
}

#[cfg(target_family = "windows")]
fn get_random_file(prompt_path:String) -> String {
    //! gets a random file from the default directory.
    //! What it essentially does is create a heap allocated mapping
    //! of each file by mapping each file to an index and then picking
    //! one to print by random. Should the
    let config_dir = configuration::utilities::get_config_directory_path().unwrap();
    let prompts_dir = format!(
        "{config_dir}\\{prompt_path}",
        
    );
    let file_at_path = PathBuf::from(&prompts_dir);

    // if the prompts directory is empty, we actually want to display a friendly message
    // to the user as a "tutorial"
    let directory:ReadDir = match fs::read_dir(file_at_path) {
        Ok(v) => v,
        Err(e) => match e.kind() {
            // file does not exist
            io::ErrorKind::NotFound => return 
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n does not exist!
            \n\nPlease refer to the readme for more details."),
            io::ErrorKind::PermissionDenied => return
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n lacks the permissions to be read!"),
            io::ErrorKind::NotADirectory => return 
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n is not a directory!
            \n\nPlease refer to the readme for more details."),
            _=>{ eprintln!("output::get_random_file() ran into an unknown error: {e}"); exit(1)}
        }
    };
    // index mapping
    let init_directory_map:Vec<DirEntry> = directory.filter_map(|file| file.ok()).collect();
    let boxed=init_directory_map.into_boxed_slice();
    let files_in_dir = boxed.len();
    if files_in_dir == 0{
        return format!("{} is empty!", prompts_dir)
    };
    let max_range = 0..files_in_dir;
    let index= rand::random_range(max_range);
    let file_chosen=&boxed[index].path();
    convert_file_to_string(file_chosen.clone())
}

#[cfg(target_family = "unix")]
fn get_random_file(prompt_path:String) -> String {
    //! gets a random file from the default directory.
    //! What it essentially does is create a heap allocated mapping
    //! of each file by mapping each file to an index and then picking
    //! one to print by random. Should the
    let config_dir = configuration::utilities::get_config_directory_path().unwrap();
    let prompts_dir = format!(
        "{config_dir}/{prompt_path}",
        
    );
    let file_at_path = PathBuf::from(&prompts_dir);

    // if the prompts directory is empty, we actually want to display a friendly message
    // to the user as a "tutorial"
    let directory:ReadDir = match fs::read_dir(file_at_path) {
        Ok(v) => v,
        Err(e) => match e.kind() {
            // file does not exist
            io::ErrorKind::NotFound => return 
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n does not exist!
            \n\nPlease refer to the readme for more details."),
            io::ErrorKind::PermissionDenied => return
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n lacks the permissions to be read!"),
            io::ErrorKind::NotADirectory => return 
            format!("If you're seeing this message: your prompts directory\n`{prompts_dir}`\n is not a directory!
            \n\nPlease refer to the readme for more details."),
            _=>{ eprintln!("output::get_random_file() ran into an unknown error: {e}"); exit(1)}
        }
    };
    // index mapping
    let init_directory_map:Vec<DirEntry> = directory.filter_map(|file| file.ok()).collect();
    let boxed=init_directory_map.into_boxed_slice();
    let files_in_dir = boxed.len();
    if files_in_dir == 0{
        return format!("{} is empty!", prompts_dir)
    };
    let max_range = 0..files_in_dir;
    let index= rand::random_range(max_range);
    let file_chosen=&boxed[index].path();
    convert_file_to_string(file_chosen.clone())
}

/* prompt */
impl MessagePrompt for settings::Prompt {
    fn string(self) -> String {
        let colors = self.parse_colors();
        if let Some(motd) = self.motd() {
            // prints the message of the day
            return format!("{}", motd.color(colors.text));
        }
        // if the user has a file they'd like to display
        // the function should automatically display that file
        // in place of the randomly selected (None) option.
        match self.file_to_display() {
            Some(prechosen_file) => convert_file_to_string(prechosen_file.into())
                .color(colors.text)
                .to_string(),
            None => get_random_file(
                self.prompts_directory()
            )
            .color(colors.text)
            .to_string(),
        }
    }
}

/*System information*/
#[derive(Clone, Debug)]
struct SysEntry{
    pub title: &'static str,
    pub message: String
}
impl SysEntry{
    fn new(t:&'static str, entry:String)-> SysEntry{
        SysEntry{
            title: t,
            message: entry
        }
    }
}



/*
* the functions below handle the outputting for the string method.
*/
fn handle_date(datetime: DateTime<Local>)-> SysEntry{
    //! Creates the SysInfoEntry for the date
    let date=systemclock::get_date_default(datetime).underline().to_string();
    SysEntry::new("Date:", date)
}
fn handle_time(datetime: DateTime<Local>, clock_format:ClockSettings,colors:SysInfoColors)-> SysEntry{
    //! Creates the SysInfoEntry for the time

    /*
    * NOTE:
    * we actually just format the strings with these you can safely
    * ignore these lines up until the next comment.
    */ 
    let hour = datetime.hour();
    let minute = datetime.minute();
    let minute=match minute{
        0..10=> format!("0{minute}",),
        _=>format!("{}", minute),
    
    };
    let second = datetime.second();
    let second = match second {
        0..10=> format!("0{second}",),
        _=>format!("{}", second),

    };

    // actual time formatting starts here.
    let time24= format!("{}:{}:{}", 
        hour, minute, second
    );

    let (is_pm, hour12): (bool, u32)= datetime.hour12();
    let ampm = if is_pm {"PM"} else {"AM"};
    let time12= format!("{}:{}:{}",
        hour12,
        minute,
        second,
    );
    
    let time = match clock_format{
        ClockSettings::TwelveHour=>{
            time12

        },
        ClockSettings::Military=>{
            time24
        },
        ClockSettings::Both=> {
            format!("{} ({} {})", 
                time24,
                time12.color(colors.second_clock), 
                ampm
            )
        }
    };
    SysEntry::new("Time:", time)
}


// handle cpu entries.
fn handle_cpu(system: &System)-> SysEntry{
    //! Creates the SysEntry for the CPU name
    let cpu = system.cpus()[0].brand();
    SysEntry::new("CPU Model:", cpu.to_string())
}
fn handle_cores(system: &System)-> SysEntry{
    //! Creates the SysEntry for the CPU core count
    let cores = system.cpus().len();
    SysEntry::new("Logical cores:", cores.to_string())
}

fn handle_kernel()-> SysEntry{
    //! Handles the SysEntry for kernel information.
    let kernel = match System::kernel_version(){
        Some(v)=>v,
        None=> "Unknown Kernel".into()
    };
    SysEntry::new("Kernel:", kernel)
}

/* Memory Section. */

// Memory constants
const KIB_THRESHOLD:f64 = 1024_f64;
const MIB_THRESHOLD:f64 = 1048576_f64; 
const GIB_THRESHOLD:f64 = 1073741824_f64; 
const TIB_THRESHOLD:f64 = 1099511627776_f64;


enum ConvertTo{
    /// No conversion to be done
    None,
    /// Compress to KiB
    KiB,
    /// Compress to MiB
    MiB,
    /// Compress to GiB
    GiB,
    /// Compress to TiB
    TiB,
}

fn memory_use_to_color(in_string: String, percent_use:f64, colors: SysInfoColors)-> String{
    //! Colors the memory based on the amount used
    //! from the enum defined in the config::settings.
    let colorization= match percent_use{
        0.0..0.45=>  in_string.color(colors.low_memory_usage),
        0.45..0.75=> in_string.color(colors.med_memory_usage),
        0.75..1.0=> in_string.color(colors.high_memory_usage),
        _=> panic!("this number (pct= {percent_use}) should not be possible.")
    };
    colorization.to_string()
}
fn make_human_readable(bytes:f64)->(String, f64){
    //! condenses the bytes down to a human readable format.
    //! Returns the Unit(<String>) and the bytes down to their
    //! smallest factorable size. (<f64>) as a tuple. 
    //!
    //! i.e. (`unit`, `byte`)  => `("KiB", 200_f64)`
    let (unit, conversion_equation)= match bytes{
        0_f64..KIB_THRESHOLD=> ("B", ConvertTo::None),
        KIB_THRESHOLD..MIB_THRESHOLD=>("KiB",ConvertTo::KiB),
        MIB_THRESHOLD..GIB_THRESHOLD=>("MiB",ConvertTo::MiB),
        GIB_THRESHOLD..TIB_THRESHOLD=>("GiB", ConvertTo::GiB),
        TIB_THRESHOLD..=f64::MAX => ("TiB", ConvertTo::TiB),
        _ => {
            eprintln!("reached the maximum size");
            exit(1)
        }
    };


    let conversionfactor=1024_f64;
    let unit = unit.to_string();

    match conversion_equation{
        // these should in theory all be safe to type cast into f64 as they all be small enough 
        // to fit into a 64-bit float. 
        ConvertTo::None=> (unit, bytes),
        ConvertTo::KiB=>  (unit, bytes/conversionfactor),
        ConvertTo::MiB=>  (unit, bytes/conversionfactor.powi(2)),
        ConvertTo::GiB=>  (unit, bytes/conversionfactor.powi(3)),
        ConvertTo::TiB=>  (unit, bytes/conversionfactor.powi(4)),
    }
}

fn handle_memory(display_setting:&ShowMemory, system:&System ,colors:SysInfoColors)-> SysEntry {
    //! Handles the SysEntry for memory information.
    // We want to make a quick bindings to field to get an accurate percent usage.
    const TITLE:&str = "Memory:";
    let total_binding=system.total_memory() as f64;
    let used_binding=system.used_memory() as f64;

    let (units_total,mem_total) = make_human_readable(total_binding);
    if *display_setting == ShowMemory::Total{
        return SysEntry::new(TITLE, format!("{:.2} {}", mem_total,units_total))
    }

    // if we have a memory error, its because of this line here.
    // but that shouldn't happen unless we have terabytes of RAM
    // ( : going to fix this eventually : )
    let (used_from_total_units, used_from_total) = make_human_readable(total_binding-used_binding);
    let pct:f64= used_binding/total_binding;

    let memory= match display_setting{
        ShowMemory::Minimal=>{
            format!("{used_from_total:.2} {used_from_total_units} available/{mem_total:.2} {units_total}")
        },
        ShowMemory::All=> {
            // we don't need to calculate the free unless we're showing all. 
            let (units_free,mem_free):(String, f64) = make_human_readable(system.free_memory() as f64);
            let free_string=format!("{mem_free:.2} {units_free}");
            let percentage_string=format!("{:.2}/100%", pct * 100_f64);

            format!("{used_from_total:.2} {used_from_total_units} available/{mem_total:.2} {units_total} ({}) => {} free",

            memory_use_to_color(percentage_string, pct, colors),
            memory_use_to_color(free_string, pct, colors)
        )}
        ShowMemory::Total=> panic!("This should have already returned in an earlier statement in this function.")
    };
    
    SysEntry::new(TITLE, memory)
}

fn handle_uptime(colors:SysInfoColors)-> SysEntry{
    //! handles the output of system uptime information
    let uptime= Uptime::calculate_uptime(System::uptime());
    let uptime_string= match uptime.uptime{
        0..60=> format!("{} {}", uptime.seconds, uptime.second_units.color(colors.uptime_time_units)),
        60..3600=>format!("{} {} {} {}", 
            uptime.minutes, uptime.minute_units.color(colors.uptime_time_units), 
            uptime.seconds, uptime.second_units.color(colors.uptime_time_units)
        ),
        3600..86400=>format!("{} {} {} {} {} {}",
            uptime.hours, uptime.hour_units.color(colors.uptime_time_units),
            uptime.minutes, uptime.minute_units.color(colors.uptime_time_units), 
            uptime.seconds, uptime.second_units.color(colors.uptime_time_units),
        ),
        86400..=u64::MAX=>format!("{} {} {} {} {} {} {} {}",
            uptime.days, uptime.day_units.color(colors.uptime_time_units),
            uptime.hours, uptime.hour_units.color(colors.uptime_time_units),
            uptime.minutes, uptime.minute_units.color(colors.uptime_time_units), 
            uptime.seconds, uptime.second_units.color(colors.uptime_time_units),

        )
    };
    SysEntry::new("Uptime:", uptime_string)

}


impl MessagePrompt for settings::SysInfo{
    fn string(self) -> String {
        let colors = self.parse_colors();
        let mut string = String::new(); // default string state.
        

        
        let section_title=self.section_title_options();
        let section_title_colors=section_title.parse_colors();

        let banner = format!("{} {} {}\n",
            section_title.left_border().color(section_title_colors.borders), 
            self.custom_title().color(section_title_colors.text), 
            section_title.right_border().color(section_title_colors.borders)
        );
        
        match section_title.background_color(){
            Some(x)=> if x.trim().to_lowercase().as_str() == "none" {string.push_str(banner.as_str())} else { string.push_str(banner.on_color(section_title_colors.background).to_string().as_str())},
            &None=> string.push_str(banner.as_str()),
        }

        // get all necessary information.
        /* NOTE: currently we get ALL information relevant to time and date at once
         * instead of checking at runtime currently. In the future; we may want to
         * add conditionals to create a mapping of the booleans for sysinfo specifically.
         */

        let system=sysinfo::System::new_with_specifics(
            RefreshKind::everything().without_processes());

        // no matter what, this will always need to be calculated
        let datetime:chrono::DateTime<Local> =Local::now();

        let mut what_to_print: Vec<SysEntry> = Vec::new();

        /*TODO: allow users to format the date/time using strftime formatting.
        * should be easy to do, modules should be appended to systemclock.
        *
        * NOTE: This is not implemented in the initial release because 
        * the project just needs to be shipped at this point.
        */
        if self.show_date(){
            what_to_print.push(handle_date(datetime));
        }
        if self.show_time(){
            what_to_print.push(handle_time(datetime, self.clock_format(), colors));
        }
        if self.show_cpu(){
            what_to_print.push(handle_cpu(&system));
        }
        if self.show_cores(){
            what_to_print.push(handle_cores(&system));
        }
        if self.show_kernel(){
            what_to_print.push(handle_kernel());
        }
        if self.show_memory(){
            what_to_print.push(handle_memory(&self.show_mem_info(), &system, colors));
        }
        if self.show_uptime(){
            what_to_print.push(handle_uptime(colors));
        }
        for entry in what_to_print{
            string.push_str(format!("{} {}\n", entry.title.color(colors.info_text), entry.message).as_str())
        }

        string
    }
}
