pub mod parse;
pub mod settings;
pub mod utilities;

#[doc(hidden)]
/// default constants.
pub mod defaults {
    /// Default colors used throughout the program.
    pub mod colors {
        use colored::Color;
        /* section titles */
        /// Default color used the background for highlighted text.
        pub const DEFAULT_BACKGROUND: Color = Color::TrueColor {
            r: 0x2a,
            g: 0x2a,
            b: 0x2a,
        };
        /// Default color of the section title border characters.
        pub const DEFAULT_TITLE_BORDER_COLOR: Color = Color::Yellow;

        /* intro */
        pub const DEFAULT_USERNAME: Color = Color::Blue;
        pub const DEFAULT_AT_SIGN: Color = Color::Blue;
        pub const DEFAULT_HOSTNAME: Color = Color::Blue;

        /*  general text. */
        pub const DEFAULT_TEXT: Color = Color::White;

        /* sys_info */

        /// Default color used for the text inside of the all of the printable text
        /// EXCLUDING the prompt.
        /// i.e. (marked by graves)
        /// Date: `20th of April, 2026`
        /// Time: `17:40:20` `(`05:40:20 `PM)`
        /// Default color used for printing out the color of the system information:
        /// i.e. (marked by graves)
        /// `Date`: 20th of April, 2026
        /// `Time`: 17:40:20 (05:40:20 `PM)`
        pub const DEFAULT_INFO_TEXT: Color = Color::Cyan;
        /// Default color used for the 12 hour clock in the Time blob.
        /// Default Value: `Color::Blue`
        pub const DEFAULT_SECOND_CLOCK: Color = Color::Blue;

        /// Default color used when low memory usage.
        /// Default Value: `Color::Green`
        pub const DEFAULT_MEMORY_USE_LOW: Color = Color::Green;
        /// Default color used when Medium memory usage.
        /// Default Value: `Color::Yellow`
        pub const DEFAULT_MEMORY_USE_MEDIUM: Color = Color::Yellow;
        /// Default color used when High memory usage.
        /// Default Value: `Color::Red`
        pub const DEFAULT_MEMORY_USE_HIGH: Color = Color::Red;

        /// Default color of the uptime time units.
        pub const DEFAULT_UPTIME_COLORS: Color = Color::Blue;
    }
    /// Default configuration options
    pub mod configuration {
        /// The '=' in both
        /// `= Welcome {} =`
        /// and
        /// `= System Information =`
        pub mod section_titles {
            /* default border chars. */
            /// Default value: "="
            pub const DEFAULT_LEFT_BORDER: &str = "=";
            /// Default value: "="
            pub const DEFAULT_RIGHT_BORDER: &str = "=";
        }
        pub mod intro {
            // Default settings for the introduction
            /// Default welcome message.
            /// Default value: `"Welcome"`
            pub const DEFAULT_WELCOME: &str = "Welcome";
            /// Show the welcome message by default?
            /// Default value: `true`
            pub const DEFAULT_SHOW_WELCOME: bool = true;
        }
        pub mod message {
            /// Show art by default?
            /// Default value: `true`
            pub const DEFAULT_SHOW_MESSAGE: bool = true;
        }

        pub mod sysinfo {
            // Default settings for SystemInformation
            pub const DEFAULT_SYS_TITLE: &str = "System Information";
            pub const DEFAULT_SHOW_SYSINFO: bool = true;

            /* display options */
            pub const DEFAULT_SHOW_DATE: bool = true;
            pub const DEFAULT_SHOW_TIME: bool = true;

            // NOTE: can also be expressed as "military"
            pub const DEFAULT_CLOCK_FORMAT: &str = "both";

            pub const DEFAULT_SHOW_KERNEL: bool = true;
            pub const DEFAULT_SHOW_CPU: bool = true;
            pub const DEFAULT_SHOW_CORES: bool = true;
            pub const DEFAULT_SHOW_MEMORY: bool = true;
            pub const DEFAULT_SHOW_MEM_INFO: &str = "ALL";
            pub const DEFAULT_SHOW_UPTIME: bool = true;
        }

        /* config file defaults*/
        ///Default configuration directory
        pub const XDG_CONFIG_DIRECTORY: &str = env!("CONFIG_DIRECTORY");
        ///Default configuration file name.
        pub const XDG_CONFIG_FILENAME: &str = "config.toml";
        ///Default Prompt directory
        pub const PROMPTS_DIRECTORY: &str = "prompts";
    }
}

// integration tests
/*
* NOTE:
* The section below is to be used as part of the debug build to check toml serialization.
* I haven't written any tests yet for the configuration part of the project, but if I did,
* they'd come down here
*/
#[cfg(debug_assertions)]
mod tests {
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use crate::modules::configuration::settings::Configuration;
    /// these tests will be checked at build time as well.
    #[test]
    fn integration_test_access_intro_methods() {
        let config = Configuration::create_default();
        assert_eq!(
            config.intro.custom_welcome(),
            defaults::configuration::intro::DEFAULT_WELCOME
        );
        // this by default would be checked when outputting
        // the print statements, the None type indicates that
        // the field in the toml file was empty or not provided.
        assert_eq!(
            config.intro.name(),
            &None,
            "Failed to access the name field of intro from the defined method"
        );
        assert_eq!(config.intro.username_color(), &None,);
        assert_eq!(config.intro.at_sign_color(), &None);
        assert_eq!(config.intro.hostname_color(), &None);
    }

    #[test]
    fn integration_test_access_prompt_methods() {
        let config = Configuration::create_default();

        assert_eq!(
            config.prompt.prompts_directory(),
            defaults::configuration::PROMPTS_DIRECTORY,
            "Failed to access the prompt field from the defined methods.
                \nEnsure that the returned string is not the absolute path but the substring
                \nthat would normally be it's own directory inside of the user's XDG configuration directory."
        );
        assert_eq!(
            config.prompt.motd(),
            &None,
            "Failed to access the motd field from the defined method."
        );
        assert_eq!(
            config.prompt.file_to_display(),
            &None,
            "failed to access the file display method."
        );
        assert_eq!(
            config.prompt.text_color(),
            &None,
            "failed to access the text color method."
        )
    }
    #[test]
    fn integration_test_access_sysinfo_methods() {
        let config = Configuration::create_default();
        // why i didn't do this before, idk.
        let v = config.system_information;
        const EMPTY: &Option<String> = &None;

        assert_eq!(
            v.info_text_color(),
            EMPTY,
            "failed to get the correct text color value"
        );
        assert_eq!(
            v.info_text_color(),
            EMPTY,
            "failed to get the correct text color"
        );
        assert_eq!(v.sub_clock_color(), EMPTY);
        assert_eq!(
            v.custom_title(),
            defaults::configuration::sysinfo::DEFAULT_SYS_TITLE
        );
        assert_eq!(
            v.show_date(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_DATE
        );
        assert_eq!(
            v.show_time(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_TIME
        );
        assert_eq!(
            v.show_kernel(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_KERNEL
        );
        assert_eq!(
            v.show_cpu(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_CPU
        );
        assert_eq!(
            v.show_cores(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_CORES
        );
        assert_eq!(
            v.show_memory(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_MEMORY
        );
        //
        use settings::ShowMemory;
        // this value is not included in the rest of the other defaults since this
        // is a one-time check, and is handled inside of the method itself.
        // we need to use this call here in order to check that it had parsed
        // itself correctly.
        assert_eq!(v.show_mem_info(), ShowMemory::All);
        assert_eq!(
            v.show_uptime(),
            defaults::configuration::sysinfo::DEFAULT_SHOW_UPTIME
        );
    }
}
