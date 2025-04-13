//! Calendar days for due dates and the work schedule, without a time of day or a zone.

use crate::error::{Error, Result};

/// A day in the proleptic Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// The names of the weekdays, Monday first.
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// True for a leap year.
pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The days in a month of a year.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Date {
    /// A date, checking the day exists.
    pub fn new(year: i32, month: u32, day: u32) -> Result<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(Error::range(format!(
                "{year:04}-{month:02}-{day:02} is not a day of the calendar"
            )));
        }
        Ok(Date { year, month, day })
    }

    /// Read a date written 2025-05-20.
    pub fn parse(text: &str) -> Result<Date> {
        let bad = || Error::Parse {
            what: "a date (2025-05-20)",
            text: text.to_string(),
        };
        let parts: Vec<&str> = text.trim().split('-').collect();
        if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
            return Err(bad());
        }
        let year: i32 = parts[0].parse().map_err(|_| bad())?;
        let month: u32 = parts[1].parse().map_err(|_| bad())?;
        let day: u32 = parts[2].parse().map_err(|_| bad())?;
        Date::new(year, month, day)
    }

    /// Days since 1970-01-01, negative before it.
    pub fn number(&self) -> i64 {
        // the civil from days algorithm, run backwards
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date a number of days after 1970-01-01.
    pub fn from_number(n: i64) -> Date {
        let z = n + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Date { year, month, day }
    }

    /// The date a number of days later, or earlier for a negative number.
    pub fn add_days(&self, days: i64) -> Date {
        Date::from_number(self.number() + days)
    }

    /// Days from this date to another, negative when the other is earlier.
    pub fn days_until(&self, other: &Date) -> i64 {
        other.number() - self.number()
    }

    /// The day of the week, 0 for Monday.
    pub fn weekday(&self) -> usize {
        // 1970-01-01 was a Thursday
        (self.number() + 3).rem_euclid(7) as usize
    }

    /// True on a Saturday or Sunday.
    pub fn is_weekend(&self) -> bool {
        self.weekday() >= 5
    }

    /// The next working day on or after this one.
    pub fn working_day(&self) -> Date {
        let mut d = *self;
        while d.is_weekend() {
            d = d.add_days(1);
        }
        d
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}
