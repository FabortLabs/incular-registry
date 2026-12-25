use crate::ui::{date::Weekday, now::now, wigggle::month::Month};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| Month::new(now.date()).into())
}

/// Counts
///
/// How much there is on each day.
pub fn counts() -> Widget {
    now(|now| {
        Month::new(now.date())
            .counts((0..31).map(|day| day * 13 % 5))
            .into()
    })
}

/// Start of the week
pub fn week_start() -> Widget {
    now(|now| Month::new(now.date()).week_start(Weekday::Sunday).into())
}
