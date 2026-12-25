# Date

A calendar date without a time or time zone, for the date components.

```sh
cargo incular add date
```

- Works with incular 0.1.6

## ui/date.rs

```rust
//! A calendar date without a time or time zone, for the date components.
//!
//! It does not know what day it is, because that depends on the time zone:
//! `now` does.

use std::{fmt, str::FromStr};

/// A day in the Gregorian calendar, in the years 1 to 9999.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

/// A day of the week. It starts on Monday, as in ISO 8601.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// How many days `self` is after the last `start`, from 0 to 6.
    #[must_use]
    pub const fn days_since(self, start: Self) -> u8 {
        (self as u8 + 7 - start as u8) % 7
    }

    /// The English name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
            Self::Sunday => "Sunday",
        }
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The days in the common-year months before each month.
const BEFORE: [i32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

const fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

const fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    pub const MIN: Self = Self {
        year: 1,
        month: 1,
        day: 1,
    };
    pub const MAX: Self = Self {
        year: 9999,
        month: 12,
        day: 31,
    };

    /// `None` when there is no such day.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let exists = year >= 1
            && year <= 9999
            && month >= 1
            && month <= 12
            && day >= 1
            && day <= days_in(year, month);
        if exists {
            Some(Self { year, month, day })
        } else {
            None
        }
    }

    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// From 1 to 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// From 1 to 31.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The English name of the month.
    #[must_use]
    pub const fn month_name(self) -> &'static str {
        MONTHS[self.month as usize - 1]
    }

    /// The date in English, such as `5 March 2026`.
    #[must_use]
    pub fn long(self) -> String {
        format!("{} {} {}", self.day, self.month_name(), self.year)
    }

    #[must_use]
    pub const fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    #[must_use]
    pub const fn last_of_month(self) -> Self {
        Self {
            day: days_in(self.year, self.month),
            ..self
        }
    }

    /// The day's number, counting from 1 January of the year 1 as 0.
    const fn number(self) -> i32 {
        let years = self.year as i32 - 1;
        let leap_day = if self.month > 2 && is_leap(self.year) {
            1
        } else {
            0
        };
        years * 365 + years / 4 - years / 100
            + years / 400
            + BEFORE[self.month as usize - 1]
            + leap_day
            + self.day as i32
            - 1
    }

    /// How many days later `other` is, negative when it is earlier.
    #[must_use]
    pub const fn days_until(self, other: Self) -> i32 {
        other.number() - self.number()
    }

    #[must_use]
    pub const fn weekday(self) -> Weekday {
        // 1 January of the year 1 was a Monday.
        Weekday::ALL[self.number().unsigned_abs() as usize % 7]
    }

    /// The date `days` later, or earlier when negative. It stops at
    /// [`Self::MIN`] and [`Self::MAX`].
    #[must_use]
    pub fn add_days(self, days: i32) -> Self {
        let last = Self::MAX.number();
        let number = self.number().saturating_add(days).clamp(0, last);
        // The year this gives is right or one too small.
        let mut year = u16::try_from(number / 366 + 1).unwrap_or(Self::MAX.year);
        while year < Self::MAX.year && first_day(year + 1).number() <= number {
            year += 1;
        }
        let mut date = first_day(year);
        while date.month < 12 && date.last_of_month().number() < number {
            date.month += 1;
        }
        let day = number - date.number() + 1;
        Self {
            day: u8::try_from(day).unwrap_or(date.day),
            ..date
        }
    }

    /// The same day `months` later, or earlier when negative, or the last
    /// day of a shorter month.
    #[must_use]
    pub fn add_months(self, months: i32) -> Self {
        let index = (i32::from(self.year) - 1) * 12 + i32::from(self.month) - 1;
        let index = index.saturating_add(months);
        let Ok(year) = u16::try_from(index.div_euclid(12) + 1) else {
            return if months < 0 { Self::MIN } else { Self::MAX };
        };
        if year == 0 {
            return Self::MIN;
        }
        if year > Self::MAX.year {
            return Self::MAX;
        }
        let month = u8::try_from(index.rem_euclid(12) + 1).unwrap_or(1);
        Self {
            year,
            month,
            day: self.day.min(days_in(year, month)),
        }
    }
}

const fn first_day(year: u16) -> Date {
    Date {
        year,
        month: 1,
        day: 1,
    }
}

/// Writes the ISO 8601 form, such as `2026-03-05`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The text is not a date like `2026-03-05`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseDateError;

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a date like 2026-03-05")
    }
}

impl std::error::Error for ParseDateError {}

/// Reads the ISO 8601 form, such as `2026-03-05`.
impl FromStr for Date {
    type Err = ParseDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let shaped = text.len() == 10
            && text.bytes().enumerate().all(|(index, byte)| match index {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        if !shaped {
            return Err(ParseDateError);
        }
        let part = |from: usize, to: usize| text[from..to].parse::<u16>().ok();
        let small = |from, to| part(from, to).and_then(|part| u8::try_from(part).ok());
        part(0, 4)
            .zip(small(5, 7))
            .zip(small(8, 10))
            .and_then(|((year, month), day)| Self::new(year, month, day))
            .ok_or(ParseDateError)
    }
}
```
