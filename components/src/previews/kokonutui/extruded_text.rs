use crate::ui::{kokonutui::extruded_text::ExtrudedText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    ExtrudedText::new("Solid").into()
}

/// Coloured sides
pub fn accent() -> Widget {
    ExtrudedText::new("Deeper")
        .accent(hex(0x00f9_7316))
        .depth(22)
        .into()
}
