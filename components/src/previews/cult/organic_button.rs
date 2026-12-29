use crate::ui::{cult::organic_button::OrganicButton, icon::Glyph, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    OrganicButton::new("Plan a visit", || {}).into()
}

/// Colors and icon
pub fn colors() -> Widget {
    OrganicButton::new("Add to list", || {})
        .glyph(Glyph::Plus)
        .colors(hex(0xd9_f9_9d), hex(0x1a_2e_05))
        .into()
}
