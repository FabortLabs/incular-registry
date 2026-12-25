use crate::ui::{magicui::comic_text::ComicText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    ComicText::new("BOOM!").into()
}

/// Colours
pub fn colors() -> Widget {
    ComicText::new("SPLASH!")
        .colors(hex(0x67_e8_f9), hex(0x25_63_eb))
        .size(48.0)
        .into()
}
