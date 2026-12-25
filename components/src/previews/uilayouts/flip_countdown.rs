use crate::ui::{date::Date, now::now, uilayouts::flip_countdown::FlipCountdown};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    now(|now| {
        let today = now.date();
        let new_year = Date::new(today.year() + 1, 1, 1).unwrap_or(today);
        let midnight = i64::from(today.days_until(new_year)) * 86_400;
        let left = midnight - now.local().rem_euclid(86_400);
        let left = Duration::from_secs(u64::try_from(left).unwrap_or(0));
        FlipCountdown::new("New year", left).into()
    })
}
