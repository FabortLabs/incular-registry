use crate::ui::diceui::angle_slider::AngleSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    AngleSlider::new("Rotation", Signal::new(45)).into()
}

/// Steps
///
/// Only every 45 degrees can be picked.
pub fn steps() -> Widget {
    AngleSlider::new("Direction", Signal::new(135))
        .step(45)
        .into()
}

/// Sizes
pub fn sizes() -> Widget {
    let sizes = [80.0, 120.0, 160.0];
    let sliders = sizes
        .map(|size| AngleSlider::new(format!("Angle, {size} wide"), Signal::new(200)).size(size));
    Row::new(sliders)
        .main_axis_size(MainAxisSize::Min)
        .spacing(20.0)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    AngleSlider::new("Rotation", Signal::new(90))
        .enabled(false)
        .into()
}
