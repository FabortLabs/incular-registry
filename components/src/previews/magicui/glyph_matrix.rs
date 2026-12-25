use crate::ui::{magicui::glyph_matrix::GlyphMatrix, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    GlyphMatrix::new().into()
}

/// Zeros and ones
pub fn binary() -> Widget {
    GlyphMatrix::new()
        .glyphs("01")
        .color(hex(0x22_c5_5e))
        .fades(false)
        .into()
}
