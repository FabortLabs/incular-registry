use crate::ui::{fancy::text_highlighter::TextHighlighter, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    TextHighlighter::new("Marked from the start").into()
}

/// On hover
pub fn on_hover() -> Widget {
    TextHighlighter::new("Marked under the pointer")
        .on_hover()
        .into()
}

/// Colour
pub fn color() -> Widget {
    TextHighlighter::new("Mint, for a change")
        .color(hex(0xa7_f3_d0))
        .into()
}
