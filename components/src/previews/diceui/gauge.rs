use crate::ui::{diceui::gauge::Gauge, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    Gauge::new("Speed", 85.0, 0.0, 140.0).into()
}

/// Full circle
///
/// `angles` says where it starts and ends, clockwise from the top.
pub fn circle() -> Widget {
    Gauge::new("Battery", 62.0, 0.0, 100.0)
        .angles(0.0, 360.0)
        .into()
}

/// Size and colour
pub fn style() -> Widget {
    Gauge::new("Heat", 74.0, 0.0, 90.0)
        .size(160.0)
        .thickness(16.0)
        .color(hex(0xea_58_0c))
        .into()
}
