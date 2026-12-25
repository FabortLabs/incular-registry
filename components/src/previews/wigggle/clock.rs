use crate::ui::wigggle::{
    clock::{Clock, Dial},
    time::Time,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your app adds the offset of the time zone and sets a timer.
    let time = Time::from_seconds(10 * 3600 + 9 * 60 + 36);
    Row::new([
        Clock::new("London", time),
        Clock::new("London", time).dial(Dial::Roman),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
