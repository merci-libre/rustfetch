use super::defaults::configuration::{intro::*, message::*, section_titles::*, sysinfo::*, *};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::rc::Rc;

// This file handles the parsing of the user's self-defined configuration
// file inside of their xdg configuration directory. Rustfetch is organized
// as following:

/*

[ Welcome user@hostname! ] <- UserMessage + Header

this is a prompt from a text file in ~/.config/shellrandomgreeter/prompts/{x} <-

[ System information ] <- SystemInformation + Header
Date: dd of mm, yyyy
Time: hh:mm:ss (hh:mm:ss AM/PM) # 12 hour format

CPU Model: {cpu}
Logical Cores: {cpu core count}
Kernel: {Kernel name and version}->
Memory: available/total_available (use%/100% => amount free)
Uptime: {days} days {hours} hours {minutes} minutes {seconds}

*/

/*
* NOTE:
* - all defaults (including colors) are defined in the mod.rs file.
* - all default boolean values will return `true` for their enumerations.
* - please read the section below...
*
* [ For the sake of my sanity...]
* Some parts of the parsing occurs in ./parse.rs or in ../shellrandomgreeter/prompt.rs,
* any thing involved with color will be deserialized in parse.rs, anything text formatting
* related will be resolved in ../shellrandomgreeter/prompt.rs. It just makes the most sense to
* organize it this way.
*
* Unless you can find a better way of handling them-- they are off limits :_)
*/

/// Sets the colors of the title for each section.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SectionTitles {
    /* colors */
    text_color: Option<String>,
    background_color: Option<String>,
    border_color: Option<String>,

    left_border: Option<String>,
    right_border: Option<String>,
}
impl SectionTitles {
    pub fn as_rc(self) -> Rc<Self> {
        //! returns self as a reference counter
        Rc::new(self)
    }
    pub fn as_ref(&self) -> &Self {
        //! returns self as a reference.
        self
    }
    pub fn text_colors(&self) -> &Option<String> {
        //! returns the text colors used set by the user inside of their config file.
        &self.text_color
    }
    pub fn background_color(&self) -> &Option<String> {
        //! returns the background colors used set by the user inside of their config file.
        &self.background_color
    }
    pub fn border_color(&self) -> &Option<String> {
        &self.border_color
    }
    pub fn left_border(&self) -> &str {
        //! returns the character used on the left border of the titles.
        match &self.left_border {
            Some(v) => v,
            None => DEFAULT_LEFT_BORDER,
        }
    }
    pub fn right_border(&self) -> &str {
        //! returns the character used on the right border of the titles.
        match &self.right_border {
            Some(v) => v,
            None => DEFAULT_RIGHT_BORDER,
        }
    }
}

/// Allows the user to customize their own welcome message
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct IntroMessage {
    /// What the user is greeted with at start up.
    custom_welcome: Option<String>,
    /// Include username@hostname or use a custom name
    ///
    /// If no name is given or excluded from the `.toml`
    /// file, the name will default to the username@hostname
    /// format.
    name: Option<String>,

    /* colors */
    username_color: Option<String>,
    at_sign_color: Option<String>,
    hostname_color: Option<String>,
}
impl IntroMessage {
    pub fn as_rc(self) -> Rc<Self> {
        //! returns self as a reference counter
        Rc::new(self)
    }
    pub fn as_ref(&self) -> &Self {
        //! returns self as a reference.
        self
    }
    pub fn custom_welcome(&self) -> &str {
        //! returns the custom welcome string set by the user inside of their config file.
        match &self.custom_welcome {
            Some(v) => v,
            None => DEFAULT_WELCOME,
        }
    }
    pub fn name(&self) -> &Option<String> {
        //! returns the custom name set by the user inside of their config file.
        //! If the user omits this, then this will return 'None', otherwise returns
        //! `Some(v)`
        &self.name
    }

    // NOTE:
    // these are handled seperately inside of parse.rs
    pub fn username_color(&self) -> &Option<String> {
        //! returns the custom name color set by the user inside of their config file.
        &self.username_color
    }
    pub fn at_sign_color(&self) -> &Option<String> {
        //! returns the custom color used for the `@` inside of "{user}@{host}"
        //! set by the user inside of their config file.
        &self.at_sign_color
    }
    pub fn hostname_color(&self) -> &Option<String> {
        //! returns the custom hostname color set by the user inside of their config file.
        &self.hostname_color
    }
}

/// Allows the user to customize the default prompt settings.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Prompt {
    /// allows the user to choose a file by name
    file_to_display: Option<String>,
    /// create a static string to display rather than a file:
    motd: Option<String>,
    /// Change the Display Color of the prompt. Default is to use whatever color is
    /// used by the terminal for text.
    // NOTE: colorful text inside of files will print out normally when not set :).
    color: Option<String>,
}

impl Prompt {
    pub fn as_rc(self) -> Rc<Self> {
        //! returns self as a reference counter
        Rc::new(self)
    }
    pub fn as_ref(&self) -> &Self {
        //! returns self as a reference.
        self
    }
    pub fn copy(self) -> Self {
        //! returns ownership of the self.
        self
    }
    // NOTE:
    // these are handled seperately inside of the printing section inside of ../shellrandomgreeter/prompt.rs
    pub fn file_to_display(&self) -> &Option<String> {
        //! returns the path of the file to display that the user set in their configuration file.
        &self.file_to_display
    }
    pub fn motd(&self) -> &Option<String> {
        //! returns the string to display in place of a random prompt that the user set in their
        //! configuration file.
        &self.motd
    }
    // NOTE:
    // this is handled seperately inside of parse.rs
    pub fn text_color(&self) -> &Option<String> {
        //! returns the color the user wants to use as default for displaying text.
        &self.color
    }
}

/// This enum is used post-deserialization to customize the amount of information provided for the clock.
#[derive(PartialEq, Debug, Copy, Clone)]
pub enum Clock {
    /// 12 hour clock (am/pm) ["12hr"]
    TwelveHour,
    /// 24 hour clock ["24hr", "military"]
    Military,
    /// Shows both the 12 and 24 hour clock.
    Both,
}

/// This enum is used post-deserialization to customize the amount of information provided for the memory.
#[derive(PartialEq, Debug, Copy, Clone)]
pub enum ShowMemory {
    /// Displays: {used}/{total} (used%/100% => {free memory})
    All,
    /// Displays: {used}/{total}
    Minimal,
    /// Displays: {total}
    Total,
    None,
}

/// Allows the user to show certain specifications in their system information
/// section; omission from the user's configuration file will default it to show.

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SysInfo {
    /// customizes the title (default="System Information").
    custom_title: Option<String>,

    /* colors */
    /// Color of each titles:
    /// - `Date:`
    /// - `Time:`
    /// - ...
    info_text_color: Option<String>,
    /// color of the second clock if both are chosen.
    sub_clock_color: Option<String>,

    /* options to show or omit information */
    show_date: Option<bool>,
    show_time: Option<bool>,
    clock_format: Option<String>,
    show_kernel: Option<bool>,
    show_cpu: Option<bool>,
    show_cores: Option<bool>,
    show_memory: Option<bool>,
    show_memory_information: Option<String>,
    show_uptime: Option<bool>,
}

impl SysInfo {
    pub fn as_rc(self) -> Rc<Self> {
        //! returns self as a reference counter
        Rc::new(self)
    }
    pub fn as_ref(&self) -> &Self {
        //! returns self as a reference.
        self
    }
    pub fn copy(self) -> Self {
        //! returns ownership of the self.
        self
    }
    pub fn info_text_color(&self) -> &Option<String> {
        //! returns the color for the titles defined by the user.
        //! i.e.:
        //! - (Date:)
        //! - (Time:)
        //! - (CPU Model:)
        //! ...
        &self.info_text_color
    }
    pub fn sub_clock_color(&self) -> &Option<String> {
        //! returns the second clock color defined by the user if
        //! both clocks are shown.
        &self.sub_clock_color
    }
    pub fn show_date(&self) -> bool {
        //! returns whether or not the user wants to show the system date
        match self.show_date {
            Some(v) => v,
            None => DEFAULT_SHOW_DATE,
        }
    }
    pub fn show_time(&self) -> bool {
        //! returns whether or not the user wants to show the system date
        match self.show_time {
            Some(v) => v,
            None => DEFAULT_SHOW_TIME,
        }
    }
    pub fn custom_title(&self) -> &str {
        //! returns the custom title set by the user in their config file.
        match &self.custom_title {
            Some(v) => v,
            None => DEFAULT_SYS_TITLE,
        }
    }
    pub fn show_kernel(&self) -> bool {
        //! returns whether or not the user wants to show their kernel information.
        match self.show_kernel {
            Some(v) => v,
            None => DEFAULT_SHOW_KERNEL,
        }
    }
    pub fn show_cpu(&self) -> bool {
        //! returns whether or not the user wants to show their cpu information.
        match self.show_cpu {
            Some(v) => v,
            None => DEFAULT_SHOW_CPU,
        }
    }
    pub fn show_cores(&self) -> bool {
        //! returns whether or not the user wants to show their core count information.
        match self.show_cores {
            Some(v) => v,
            None => DEFAULT_SHOW_CORES,
        }
    }
    pub fn show_memory(&self) -> bool {
        //! returns whether or not the user wants to show total memory on the system.
        match self.show_memory {
            Some(v) => v,
            None => DEFAULT_SHOW_MEMORY,
        }
    }
    pub fn show_mem_info(&self) -> ShowMemory {
        //! returns whether or not the user wants to show all the available .
        match &self.show_memory_information {
            Some(v) => match v.to_lowercase().as_str() {
                "all" => ShowMemory::All,
                "min" | "minimal" => ShowMemory::Minimal,
                "max" | "total" => ShowMemory::Total,
                _ => ShowMemory::All,
            },
            // matches default case...
            None => ShowMemory::All,
        }
    }
    pub fn show_uptime(&self) -> bool {
        //! returns whether or not the user wants to show their uptime information.
        match self.show_uptime {
            Some(v) => v,
            None => DEFAULT_SHOW_UPTIME,
        }
    }
}

/// Allows the user to enable or disable certain parts of the
/// prompt to allow for a more customized experience.
#[derive(Serialize, Deserialize, Copy, Clone, Debug)]
pub struct Show {
    show_welcome: Option<bool>,            // welcome user@host
    show_message: Option<bool>,            // message
    show_system_information: Option<bool>, // sysinfo
}
impl Show {
    pub fn show_welcome(&self) -> bool {
        //! returns whether or not the user want's to show the welcome message
        match self.show_welcome {
            Some(v) => v,
            None => DEFAULT_SHOW_WELCOME,
        }
    }
    pub fn show_message(&self) -> bool {
        //! returns whether or not the user want's to show the prompt/motd
        match self.show_message {
            Some(v) => v,
            None => DEFAULT_SHOW_MESSAGE,
        }
    }
    pub fn show_system_information(&self) -> bool {
        //! returns whether or not the user want's to show the welcome message
        match self.show_system_information {
            Some(v) => v,
            None => DEFAULT_SHOW_SYSINFO,
        }
    }
}

/// Base configuration settings
///
/// layout:
/// - welcome_message -> user@hostname
/// - prompt: the art prompt
/// - system_information -> datetime, cpu, mem, kernel, uptime
/// - show: -> options to omit certain features
#[derive(Serialize, Deserialize, Clone, Debug)]

pub struct Configuration {
    /// location of the prompts directory.
    pub prompts_directory: Option<String>,
    /* settings per section */
    /// section title settings
    pub section_titles: SectionTitles,
    /// Top 'welcome' message.
    pub intro: IntroMessage,
    /// Ascii art/prompt settings
    pub prompt: Prompt,
    /// shows the system information and diagnostics.
    pub system_information: SysInfo,
    /// show/omit specific sections of the prompt.
    pub show: Show,
}
impl Configuration {
    pub fn section_titles(&self) -> &SectionTitles {
        &self.section_titles
    }
    pub fn intro(&self) -> &IntroMessage {
        &self.intro
    }
    pub fn prompt(&self) -> &Prompt {
        &self.prompt
    }
    pub fn system_information(&self) -> &SysInfo {
        &self.system_information
    }

    pub fn as_rc(self) -> Rc<Self> {
        //! returns self as a reference counter
        Rc::new(self)
    }
    pub fn as_ref(&self) -> &Self {
        //! returns self as a reference.
        self
    }

    pub fn create_default() -> Configuration {
        //! Creates the default configuration file.
        // NOTE: Default colors are defined inside of ./colors.rs, and not used here
        // since the toml crate cannot serialize the structures from `colored`. So their
        // place holder will be None. These are handled inside of parse.rs,
        Configuration {
            prompts_directory: Some(PROMPTS_DIRECTORY.to_string()),
            section_titles: SectionTitles {
                text_color: None,
                background_color: None,
                border_color: None,
                left_border: Some(DEFAULT_LEFT_BORDER.to_string()),
                right_border: Some(DEFAULT_RIGHT_BORDER.to_string()),
            },
            intro: IntroMessage {
                custom_welcome: Some(DEFAULT_WELCOME.to_string()),
                // intentionally left as none to default to user@host when printing.
                name: None,

                at_sign_color: None,
                hostname_color: None,
                username_color: None,
            },
            prompt: Prompt {
                file_to_display: None,
                motd: None,
                // NOTE: this will default to just printing normal stdout.
                color: None,
            },
            system_information: SysInfo {
                custom_title: Some(DEFAULT_SYS_TITLE.to_string()),
                info_text_color: None,
                sub_clock_color: None,
                show_date: Some(DEFAULT_SHOW_DATE),
                show_time: Some(DEFAULT_SHOW_TIME),
                clock_format: Some(DEFAULT_CLOCK_FORMAT.to_string()),
                show_kernel: Some(DEFAULT_SHOW_KERNEL),
                show_cpu: Some(DEFAULT_SHOW_CPU),
                show_cores: Some(DEFAULT_SHOW_CORES),
                show_memory: Some(DEFAULT_SHOW_MEMORY),
                show_memory_information: Some(DEFAULT_SHOW_MEM_INFO.to_string()),
                show_uptime: Some(DEFAULT_SHOW_UPTIME),
            },
            show: Show {
                show_welcome: Some(DEFAULT_SHOW_WELCOME),
                show_message: Some(DEFAULT_SHOW_MESSAGE),
                show_system_information: Some(DEFAULT_SHOW_SYSINFO),
            },
        }
    }
}
