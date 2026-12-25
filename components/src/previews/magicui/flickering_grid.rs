use crate::ui::{magicui::flickering_grid::FlickeringGrid, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    FlickeringGrid::new().into()
}

/// Colour
pub fn color() -> Widget {
    FlickeringGrid::new()
        .squares(10.0, 4.0)
        .color(hex(0x60_a5_fa))
        .brightest(0.9)
        .into()
}
