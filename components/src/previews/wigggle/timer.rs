use crate::ui::wigggle::timer::Timer;
use incular::prelude::*;
use std::time::Duration;

/// By the minute
pub fn preview() -> Widget {
    let length = Duration::from_mins(5);
    Timer::new(Signal::new(length), Signal::new(false), length).into()
}

/// For work
pub fn focus() -> Widget {
    let length = Duration::from_mins(25);
    let left = Signal::new(Duration::from_secs(1088));
    Timer::new(left, Signal::new(true), length)
        .caption("Focus")
        .into()
}
