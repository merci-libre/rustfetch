use super::sys_info::*;
use crate::modules::configuration::deserialized::DeserializedConfiguration;
use colored::{ColoredString, Colorize};

pub struct SysInfo {
    underlying: Vec<Display>,
    title: Display,
    date: Display,
    time: Display,
    cpu: Display,
    kernel: Display,
    memory: Display,
    uptime: Display,
}
impl SysInfo {
    pub fn print(self) {
        for item in self.underlying {
            if item.show {
                println!("{}", item.string)
            }
        }
    }
}
pub struct Display {
    pub show: bool,
    pub string: ColoredString,
}
pub struct Prompt {
    prompt: Display,
}
pub struct WelcomeMessage {
    welcome_message: Display,
}

pub trait Output {
    type Config;
    /// Formats the string for the outputted prompt
    fn format_output(self, colors: Self::Config) -> Display;
}

impl Output for time::Uptime {
    type Config = DeserializedConfiguration;
    fn format_output(self, config: Self::Config) -> Display {
        //! formats the output of the uptime to a nice and colorful format.

        let unit_color = config.sys_info.colors.uptime_time_units;
        let mut seconds = "seconds".color(unit_color).underline();
        let mut minutes = "minutes".color(unit_color).underline();
        let mut hours = "hours".color(unit_color).underline();
        let mut days = "days".color(unit_color).underline();
        let s = self.seconds();
        let m = self.minutes();
        let h = self.hours();
        let d = self.days();
        //
        if s == 1 {
            seconds = "second".color(unit_color).underline()
        }
        if m == 1 {
            minutes = "minute".color(unit_color).underline()
        }
        if h == 1 {
            hours = "hour".color(unit_color).underline()
        }
        if d == 1 {
            days = "day".color(unit_color).underline()
        }

        let output = match self.uptime() {
            0..60 => {
                format!("{s} {seconds}")
            }
            60..3600 => {
                format!("{m} {minutes}, {s} {seconds}")
            }
            3600..86400 => {
                format!("{h} {hours}, {m} {minutes}, {s} {seconds}")
            }
            86400..=u64::MAX => {
                format!("{d} {days}, {h} {hours}, {m} {minutes}, {s} {seconds}")
            }
        };
        Display {
            show: config.sys_info.settings.show_uptime(),
            string: ColoredString::from(output),
        }
    }
}
