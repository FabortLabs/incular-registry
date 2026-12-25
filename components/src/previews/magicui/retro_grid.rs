use crate::ui::{magicui::retro_grid::RetroGrid, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    RetroGrid::new().into()
}

/// Sunset
pub fn sunset() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 300.0),
        GradientStops::even(&[hex(0x1e_1b_4b), hex(0x9d_17_4d)]),
    );
    let floor = RetroGrid::new()
        .horizon(0.5)
        .cell(80.0)
        .color(hex(0xf4_72_b6));
    Container::new().background(sky).child(floor).into()
}
