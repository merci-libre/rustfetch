use chrono::{self, Datelike, TimeZone};
/// Data Structure for holding the information of the uptime.
pub struct Uptime {
    pub uptime: u64,
    pub days: u64,
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    // unit strings
    pub day_units: &'static str,
    pub hour_units: &'static str,
    pub minute_units: &'static str,
    pub second_units: &'static str,
}

impl Uptime {
    pub fn calculate_uptime(up: u64) -> Uptime {
        //! Calculates the uptime from the sys info crate.
        //!
        //!
        let day = up / 86400;
        let hour = ((up % 86400) / 3600) as u8;
        let minute = ((up % 3600) / 60) as u8;
        let second = (up % 60) as u8;

        // units
        let day_unit: &'static str = if day == 1 { "day" } else { "days" };
        let hour_unit: &'static str = if hour == 1 { "hour" } else { "hours" };
        let minute_unit: &'static str = if minute == 1 { "minute" } else { "minutes" };
        let seconds_unit: &'static str = if second == 1 { "second" } else { "seconds" };
        Uptime {
            uptime: up,
            days: day,
            hours: hour,
            minutes: minute,
            seconds: second,
            //units
            day_units: day_unit,
            hour_units: hour_unit,
            minute_units: minute_unit,
            second_units: seconds_unit,
        }
    }
}

fn suffix_check(day: u8) -> &'static str {
    //! adds the 'th', 'nd', 'rd', or 'st' depending on inputted number
    //! does so by using a precalculated jump table with a match statement.
    //!
    //!

    // This should be acceptable for usage in a date.
    // No need to refactor into a more complicated formula to
    // determine the appended suffix.
    //
    // Also needs to be O(1)
    match day {
        // should never be 0.
        0 | 4..=20 | 24..=30 => "th",
        //st
        1 | 21 | 31 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => panic!("failed to run a correct suffix appendation."),
    }
}

fn enumerate_month(date: u8) -> &'static str {
    match date {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => panic!("Unexpected month"),
    }
}

pub fn get_date_default<T: TimeZone>(dt_struct: chrono::DateTime<T>) -> String {
    //! Returns the date.
    let day = dt_struct.day() as u8;
    let suffix = suffix_check(day);

    let month = enumerate_month(dt_struct.month() as u8);
    let year = dt_struct.year();

    format!("{day}{suffix} of {month}, {year}")
}

#[cfg(test)]
#[test]
fn test_suffix() {
    for i in 1..=31 {
        match i {
            1 | 21 | 31 => assert_eq!(suffix_check(i), "st"),
            2 | 22 => assert_eq!(suffix_check(i), "nd"),
            3 | 23 => assert_eq!(suffix_check(i), "rd"),
            0 | 4..=20 | 24..=30 => assert_eq!(suffix_check(i), "th"),
            _ => panic!("escaped bounds"),
        }
    }
}
