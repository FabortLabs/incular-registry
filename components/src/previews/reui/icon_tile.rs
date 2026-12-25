use crate::ui::{
    icons::lucide::{BELL, HOUSE},
    reui::icon_tile::{IconTile, TileLook},
    theme::hex,
    vector::vector,
};
use incular::prelude::*;

const LOOKS: [TileLook; 5] = [
    TileLook::Outline,
    TileLook::Elevated,
    TileLook::Soft,
    TileLook::Solid,
    TileLook::Framed,
];

fn row(tiles: impl IntoIterator<Item = IconTile>) -> Widget {
    Wrap::new(tiles)
        .spacing(16.0)
        .run_spacing(16.0)
        .cross_axis_alignment(WrapCrossAlignment::Center)
        .into()
}

fn tile() -> IconTile {
    IconTile::new(|size, color| vector(HOUSE, size, color))
}

pub fn preview() -> Widget {
    row(LOOKS.map(|look| tile().look(look)))
}

/// Sizes
pub fn sizes() -> Widget {
    let sizes = [24.0, 32.0, 40.0, 48.0, 56.0];
    row(sizes.map(|size| tile().look(TileLook::Framed).size(size)))
}

/// Colours
pub fn colors() -> Widget {
    let bell = || IconTile::new(|size, color| vector(BELL, size, color)).size(48.0);
    row([
        bell().look(TileLook::Soft).color(hex(0x05_96_69)),
        bell().look(TileLook::Soft).color(hex(0xdc_26_26)),
        bell().look(TileLook::Solid).color(hex(0x25_63_eb)),
        bell().look(TileLook::Solid).color(hex(0x7c_3a_ed)),
    ])
}

/// Round
pub fn round() -> Widget {
    row(LOOKS.map(|look| tile().look(look).round(true)))
}
