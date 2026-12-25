use crate::ui::{
    calendar::{Calendar, DateRange},
    date::{Date, Weekday},
    now::now,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = Signal::new(None);
    now(move |now| Calendar::new(day.clone(), now.date()).into())
}

/// Range
///
/// The first pick is the start and the second the end.
pub fn range() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let stay = Signal::new(Some(DateRange {
        start: today.add_days(4),
        end: Some(today.add_days(9)),
    }));
    Calendar::range(stay, today).into()
}

/// First and last day
///
/// Days before `min` and after `max` cannot be picked.
pub fn limits() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    Calendar::new(Signal::new(None), today)
        .min(today)
        .max(today.add_days(14))
        .into()
}

/// Start of the week
pub fn week_start() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    Calendar::new(Signal::new(Some(today)), today)
        .week_start(Weekday::Sunday)
        .into()
}
