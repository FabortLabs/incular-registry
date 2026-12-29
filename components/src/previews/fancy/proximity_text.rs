use crate::ui::{fancy::proximity_text::ProximityText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    ProximityText::new("Come closer")
        .weights(FontWeight::W300, FontWeight::W900)
        .into()
}

/// Color
pub fn color() -> Widget {
    ProximityText::new("Warm letters")
        .weights(FontWeight::W500, FontWeight::W500)
        .color(hex(0x00f9_7316))
        .into()
}

/// Size
pub fn size() -> Widget {
    ProximityText::new("Magnified").size(32.0).grow(1.5).into()
}
