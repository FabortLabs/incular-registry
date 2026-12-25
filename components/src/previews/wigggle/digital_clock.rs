use crate::ui::wigggle::{digital_clock::DigitalClock, time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let time = Time::from_seconds(17 * 3600 + 5 * 60);
    Row::new([
        DigitalClock::new("Friday, 12 June", time),
        DigitalClock::new("New York", time).half_days(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
