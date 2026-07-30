use super::{
    defaults::{self, configuration::XDG_CONFIG_FILENAME},
    settings::{self, Configuration},
    utilities,
};
use std::{fs, io, path::PathBuf, process::exit};
use toml;

fn create_config(path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    //! Creates the empty config file, which will use all defaults.
    fs::File::create(path)?;
    let config = toml::to_string(&Configuration::create_default())?;
    fs::write(path, config)?;
    Ok(())
}

pub fn parse_configuration() -> Result<Configuration, &'static str> {
    //! Reads and searches for the user's configuration file
    //! from $HOME/.config/shellrandomgreeter/config.toml
    //!
    //! If rustfetch cannot determine the real location of this file,
    //! the program will create an empty config file.

    // try and find get the user's home directory.
    let config_directory = match utilities::get_config_directory_path() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            exit(1)
        }
    };
    if !PathBuf::from(&config_directory).exists() {
        match utilities::make_config_directory() {
            Ok(_) => (),
            Err(e) => {
                eprintln!("{e}");
                exit(1)
            }
        }
    }

    let config_file_path: PathBuf =
        PathBuf::from(format!("{config_directory}/{XDG_CONFIG_FILENAME}"));

    let initial_config = match fs::read(&config_file_path) {
        Ok(config) => config,
        Err(e) => match e.kind() {
            io::ErrorKind::PermissionDenied => return Err("The file lacks permission to be read."),
            io::ErrorKind::NotFound => {
                // if the file doesn't exist create the config file, and attempt to reparse it.
                if create_config(&config_file_path).is_err() {
                    return Err("Cannot create the config file.");
                }
                match parse_configuration() {
                    Ok(v) => return Ok(v),
                    Err(e) => {
                        eprintln!(
                            "Failed to reparse the configuration, rust returned the error:\n {e}"
                        );
                        return Err(e);
                    }
                };
            }
            _ => {
                panic!("file could not be read for the following reason: {e}")
            }
        },
    };
    let config: Configuration = match toml::from_slice(initial_config.as_slice()) {
        Ok(v) => v,
        Err(e) => panic!("Toml parsing panicked with error: {e}"),
    };

    Ok(config)
}

/// This is the deserializer for colors in parsed configurations.
pub mod coloring {

    use super::defaults;
    use super::settings;
    use colored::Color;
    use std::rc::Rc;

    fn parse_color<T: ToString>(color: T, default: Color) -> Color {
        //! parses the color from a string into a custom color.

        // appends the hashtag to the beginning of a string to avoid issues with parsing.
        let parsed_color: Rc<String> = if color.to_string().to_lowercase().as_str() != "yellow"
            && color.to_string().to_lowercase().as_str() != "purple"
            && color.to_string().to_lowercase().as_str() != "orange"
        {
            match color.to_string().len() {
                6 => {
                    let output = format!("#{}", color.to_string());
                    Rc::new(output)
                }
                _ => Rc::new(color.to_string()),
            }
        } else {
            Rc::new(color.to_string().to_lowercase())
        };
        let mut color_to_return = Color::from(parsed_color.as_str());
        // use a default text color if color white is not to be used.
        if color_to_return == Color::White && parsed_color.as_str() != "white" {
            color_to_return = default;
        }
        color_to_return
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
        pub text: Color,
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
                Some(color) => parse_color(color, Color::White),
                None => defaults::colors::DEFAULT_TEXT,
            };
            PromptColors { text: text_color }
        }
    }
}

// debugging code section
/*
* NOTE:
* The section below is to be used as part of the debug build to check toml serialization.
* I haven't written any tests yet for the configuration part of the project, but if I did,
* they'd come down here
*/
#[cfg(debug_assertions)]
mod tests {
    use super::*;
    fn mock_config() -> String {
        toml::to_string(&Configuration::create_default()).expect("bad value was serialized.")
    }
    #[test]
    fn test_access_methods_from_parse() {
        let c = mock_config();
        parse_configuration()
    }
}
