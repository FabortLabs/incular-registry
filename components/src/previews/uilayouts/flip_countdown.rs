use crate::ui::uilayouts::flip_countdown::FlipCountdown;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    FlipCountdown::new("Launch", Duration::from_secs(1_065_907)).into()
}
