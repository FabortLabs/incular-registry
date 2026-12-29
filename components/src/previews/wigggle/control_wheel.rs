use crate::ui::wigggle::control_wheel::ControlWheel;
use incular::prelude::*;

pub fn preview() -> Widget {
    ControlWheel::new(Signal::new(false), |_control| {}).into()
}
