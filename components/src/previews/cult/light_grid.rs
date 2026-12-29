use crate::ui::{cult::light_grid::LightGrid, theme::hex};
use incular::prelude::*;

/// Curved
pub fn preview() -> Widget {
    SizedBox::new()
        .height(280.0)
        .child(LightGrid::default())
        .into()
}

/// Flat
pub fn flat() -> Widget {
    let grid = LightGrid::default()
        .bulge(0.0)
        .lines(14)
        .colors([0x06_b6_d4, 0x8b_5c_f6].map(hex));
    SizedBox::new().height(280.0).child(grid).into()
}
