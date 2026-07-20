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
        pub const DEFAULT_USERNAME: Color = Color::Yellow;
        pub const DEFAULT_AT_SIGN: Color = Color::Yellow;
        pub const DEFAULT_HOSTNAME: Color = Color::Yellow;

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
        pub const XDG_CONFIG_DIRECTORY: &str = ".config/shellrandomgreeter";
        ///Default configuration file name.
        pub const XDG_CONFIG_FILENAME: &str = "config.toml";
        ///Default Prompt directory
        pub const PROMPTS_DIRECTORY: &str = "prompts";
    }
}
