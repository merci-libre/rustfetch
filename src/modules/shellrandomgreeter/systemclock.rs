#[doc(hidden)]
use super::configuration;

/// Data Structure for holding the information of the uptime.
pub struct Uptime {
    uptime: u64,
    days: u64,
    hours: u8,
    minutes: u8,
    seconds: u8,
}

impl Uptime {
    pub fn calculate_uptime(uptime: u64) -> Uptime {
        //! Calculates the uptime from the sys info crate.
        Uptime {
            uptime: uptime,
            days: uptime / 86400,
            hours: ((uptime % 86400) / 3600) as u8,
            minutes: ((uptime % 3600) % 60) as u8,
            seconds: (uptime % 60) as u8,
        }
    }
    pub fn string(self) -> ColoredString {
        //! gets the string representation of the uptime.
    }
}
