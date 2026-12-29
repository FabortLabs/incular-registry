use crate::ui::{kokonutui::liquid_slider::LiquidSlider, slider::Scale, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    LiquidSlider::new(
        "Water today",
        Signal::new(1250.0),
        Scale::new(0.0, 2000.0, 50.0),
    )
    .describe(|value| format!("{value} ml"))
    .into()
}

/// Color
pub fn color() -> Widget {
    LiquidSlider::new("Orange juice", Signal::new(3.0), Scale::new(0.0, 8.0, 0.5))
        .describe(|value| format!("{value} dl"))
        .color(hex(0x00fb_923c))
        .into()
}
