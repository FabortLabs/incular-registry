use crate::ui::{astryx::time_input::TimeInput, wigggle::time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let start = Signal::new(Time::new(9, 30, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("Start", start))
        .into()
}

/// Twelve hours
///
/// With a.m. and p.m. The value stays the same.
pub fn twelve_hours() -> Widget {
    let end = Signal::new(Time::new(17, 0, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("End", end).twelve_hours())
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    let time = Signal::new(Time::new(12, 0, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("Lunch", time).enabled(false))
        .into()
}
