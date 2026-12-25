use crate::ui::cult::hold_timer::HoldTimer;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoldTimer::new("Tea", 180).into()
}
