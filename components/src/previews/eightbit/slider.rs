use crate::ui::eightbit::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Speed", Signal::new(40.0)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Slider::new("Speed", Signal::new(70.0))
        .enabled(false)
        .into()
}
