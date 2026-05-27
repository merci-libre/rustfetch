use coloring::ColorParser;

use super::{
    defaults::{
        self,
        configuration::{XDG_CONFIG_DIRECTORY, XDG_CONFIG_FILENAME},
    },
    deserialized::{self, DeserializedConfiguration},
    settings::{self, Configuration},
};
use std::{env, fs, io, path::PathBuf};
use toml;

fn create_config(path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    //! Creates the empty config file, which will use all defaults.
    fs::File::create(path)?;
    let config = toml::to_string(&Configuration::create_default())?;
    fs::write(path, config)?;
    Ok(())
}

pub fn parse_config() -> Result<DeserializedConfiguration, &'static str> {
    //! Reads and searches for the user's configuration file
    //! from $HOME/.config/shellrandomgreeter/config.toml
    //!
    //! If rustfetch cannot determine the real location of this file,
    //! the program will create an empty config file.

    // try and find get the user's home directory.
    let find_home_dir = match env::home_dir() {
        Some(v) => v,
        None => return Err("Cannot determine path to the user's home directory."),
    }
    .into_os_string();
    let home = match find_home_dir.into_string() {
        Ok(v) => v,
        Err(_) => return Err("Could not convert some characters into valid Unicode."),
    };
    let config_path = PathBuf::from(format!(
        "{home}/{XDG_CONFIG_DIRECTORY}/{XDG_CONFIG_FILENAME}"
    ));

    let initial_config = match fs::read(&config_path) {
        Ok(config) => config,
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => return Err("The file lacks permission to be read."),
            io::ErrorKind::NotFound => {
                // if the file doesn't exist create the config file, and attempt to reparse it.
                if create_config(&config_path).is_err() {
                    return Err("Cannot create the config file.");
                }
                let reparsed = parse_config();
                if reparsed.is_err() {
                    return Err("Failed to parse the configuration");
                } else {
                    // safe to call unwrap.
                    return Ok(reparsed.unwrap());
                }
            }
            _ => {
                panic!("file could not be read for the following reason: {e}")
            }
        },
    };
    let cfg: Configuration = match toml::from_slice(initial_config.as_slice()) {
        Ok(v) => v,
        Err(e) => panic!("Toml parsing panicked with error: {e}"),
    };
    // reference counting doesn't work here..
    // cloning is also bad...
    //
    let configuration = cfg.as_rc();
    let title_settings = configuration.section_titles().clone();
    let intro_settings = configuration.intro().clone();
    let prompt_settings = configuration.prompt().clone();
    let sys_info_settings = configuration.system_information().clone();

    let deserialized = DeserializedConfiguration {
        title: deserialized::Title {
            settings: title_settings,
            colors: configuration.section_titles.parse_colors(),
        },
        intro: deserialized::Intro {
            settings: intro_settings,
            colors: configuration.intro.parse_colors(),
        },
        prompt: deserialized::Prompt {
            settings: prompt_settings,
            colors: configuration.prompt.parse_colors(),
        },
        sys_info: deserialized::SysInfo {
            settings: sys_info_settings,
            colors: configuration.system_information.parse_colors(),
        },
    };
    Ok(deserialized)
}

/// This is the deserializer for colors in parsed configurations.
pub mod coloring {

    use super::defaults;
    use super::settings;
    use colored::Color;

    fn parse_color<T: ToString>(color: T, default: Color) -> Color {
        //! parses the color from a string into a custom color.

        // since we can't actually use the # character in a toml string,
        // we actually have to append it first in order for Color:from(&str)
        // to work.

        let color_param: String;
        if color.to_string().to_lowercase().as_str() != "yellow"
            || color.to_string().to_lowercase().as_str() != "purple"
        {
            color_param = match color.to_string().len() {
                6 => format!("#{}", color.to_string()),
                _ => color.to_string(),
            };
        } else {
            color_param = color.to_string().to_lowercase();
        }

        let mut color_to_return = Color::from(color_param.as_str());
        if color_to_return == Color::White && color_param.as_str() != "white" {
            color_to_return = default;
        }
        return color_to_return;
    }

    /// Below are converted structs that are used to access the colors for each element inside of
    /// the prompt. Since each configuration section uses different naming schemes, and different
    /// amounts of what needs to be parsed for coloring;
    #[derive(Clone, Copy, Debug)]
    pub struct TitleColors {
        pub text: Color,
        pub background: Color,
        pub borders: Color,
    }
    #[derive(Clone, Copy, Debug)]
    pub struct IntroColors {
        pub username: Color,
        pub at_sign: Color,
        pub hostname: Color,
    }

    #[derive(Clone, Debug)]
    pub struct PromptColors {
        pub text: Option<Color>,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct SysInfoColors {
        pub info_text: Color,
        pub second_clock: Color,
        // memory
        pub low_memory_usage: Color,
        pub med_memory_usage: Color,
        pub high_memory_usage: Color,
        pub uptime_time_units: Color,
    }

    /// Associated Type used to parse the colors of each configuration.
    pub trait ColorParser {
        type ColorStruct;

        /// Parses the colors on each type.
        fn parse_colors(&self) -> Self::ColorStruct;
    }
    impl ColorParser for settings::SectionTitles {
        type ColorStruct = TitleColors;
        fn parse_colors(&self) -> TitleColors {
            let bg_color = match self.background_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_BACKGROUND),
                None => defaults::colors::DEFAULT_BACKGROUND,
            };
            let text_color = match self.text_colors() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_TEXT),
                None => defaults::colors::DEFAULT_TEXT,
            };
            let borders_color = match self.border_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_TITLE_BORDER_COLOR),
                None => defaults::colors::DEFAULT_TITLE_BORDER_COLOR,
            };

            TitleColors {
                background: bg_color,
                text: text_color,
                borders: borders_color,
            }
        }
    }

    impl ColorParser for settings::IntroMessage {
        type ColorStruct = IntroColors;
        fn parse_colors(&self) -> IntroColors {
            let username_color = match self.username_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_USERNAME),
                None => defaults::colors::DEFAULT_USERNAME,
            };
            let at_color = match self.at_sign_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_AT_SIGN),
                None => defaults::colors::DEFAULT_AT_SIGN,
            };
            let hostname_color = match self.hostname_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_HOSTNAME),
                None => defaults::colors::DEFAULT_HOSTNAME,
            };
            IntroColors {
                username: username_color,
                at_sign: at_color,
                hostname: hostname_color,
            }
        }
    }
    impl ColorParser for settings::SysInfo {
        type ColorStruct = SysInfoColors;
        fn parse_colors(&self) -> SysInfoColors {
            let info_text_color = match self.info_text_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_INFO_TEXT),
                None => defaults::colors::DEFAULT_INFO_TEXT,
            };
            let second_clock_color = match self.sub_clock_color() {
                Some(color) => parse_color(color, defaults::colors::DEFAULT_SECOND_CLOCK),
                None => defaults::colors::DEFAULT_SECOND_CLOCK,
            };
            let low_mem_color = defaults::colors::DEFAULT_MEMORY_USE_LOW;
            let med_mem_color = defaults::colors::DEFAULT_MEMORY_USE_MEDIUM;
            let high_mem_color = defaults::colors::DEFAULT_MEMORY_USE_HIGH;
            let uptime_color = defaults::colors::DEFAULT_UPTIME_COLORS;
            SysInfoColors {
                info_text: info_text_color,
                second_clock: second_clock_color,
                low_memory_usage: low_mem_color,
                med_memory_usage: med_mem_color,
                high_memory_usage: high_mem_color,
                uptime_time_units: uptime_color,
            }
        }
    }
    impl ColorParser for settings::Prompt {
        type ColorStruct = PromptColors;
        fn parse_colors(&self) -> Self::ColorStruct {
            let text_color = match self.text_color() {
                Some(color) => Some(parse_color(color, Color::White)),
                None => None,
            };
            PromptColors { text: text_color }
        }
    }
}
