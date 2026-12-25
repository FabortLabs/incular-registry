use crate::ui::{
    calendar::{Calendar, DateRange},
    date::Date,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your app knows the user's time zone, so it supplies today's date.
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let stay = Signal::new(Some(DateRange {
        start: today.add_days(4),
        end: Some(today.add_days(9)),
    }));
    Calendar::range(stay, today).min(today).into()
}
