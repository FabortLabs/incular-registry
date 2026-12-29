use crate::ui::{
    cult::{
        organic_card::OrganicCard,
        section_band::{BandShape, SectionBand},
    },
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    card().into()
}

/// Picture
pub fn picture() -> Widget {
    let hills = SectionBand::new(BandShape::Waves(2))
        .height(80.0)
        .color(hex(0x7c_5e_3c));
    let picture = Container::new()
        .color(hex(0xf7_d9_a8))
        .child(Align::new(Alignment::BOTTOM_CENTER, hills));
    card().picture(picture).into()
}

fn card() -> OrganicCard {
    let text = "How a small team mapped every path on the island in one summer.";
    OrganicCard::new("Story", "Walking the whole coast", text, || {})
}
