use crate::ui::ncdai::spotlight_logo::{Block, SpotlightLogo};
use incular::prelude::*;

/// The top of a square as it looks from a corner above.
fn square(x: f32, y: f32) -> Block {
    [(0.0, -48.0), (83.0, 0.0), (0.0, 48.0), (-83.0, 0.0)]
        .map(|(across, down)| Offset::new(x + across, y + down))
        .into()
}

/// Two squares. Press them.
pub fn preview() -> Widget {
    let blocks = [square(181.0, 49.0), square(85.0, 103.0)];
    let logo = SpotlightLogo::new("Incular UI", Size::new(265.0, 186.0), 32.0, blocks);
    SizedBox::new().width(320.0).child(logo).into()
}
