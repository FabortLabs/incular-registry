use crate::ui::neobrutalism::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Volume", Signal::new(40.0)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Slider::new("Volume", Signal::new(70.0))
        .enabled(false)
        .into()
}
