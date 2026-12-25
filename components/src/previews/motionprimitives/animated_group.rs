use crate::ui::{
    motionprimitives::animated_group::{AnimatedGroup, Entrance},
    theme::hex,
};
use incular::prelude::*;

/// Fade in
pub fn preview() -> Widget {
    example(Entrance::Fade)
}

/// Rise
pub fn rise() -> Widget {
    example(Entrance::Rise)
}

/// Grow
pub fn grow() -> Widget {
    example(Entrance::Grow)
}

/// Swing
pub fn swing() -> Widget {
    example(Entrance::Swing)
}

fn example(entrance: Entrance) -> Widget {
    let tiles = [0x00f9_7316, 0x0084_cc16, 0x0006_b6d4, 0x008b_5cf6];
    let tiles = tiles.map(|color| {
        Container::new().width(72.0).height(72.0).decoration(
            BoxDecoration::new()
                .color(hex(color))
                .border_radius(BorderRadius::circular(12.0)),
        )
    });
    AnimatedGroup::new(tiles, |tiles| {
        Row::new(tiles)
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
    })
    .entrance(entrance)
    .into()
}
