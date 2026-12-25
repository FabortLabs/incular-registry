use crate::ui::{magicui::sparkles_text::SparklesText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    SparklesText::new("New and shiny").into()
}

/// Gold
pub fn gold() -> Widget {
    SparklesText::new("First place")
        .colors(hex(0xfa_cc_15), hex(0xf5_9e_0b))
        .count(16)
        .into()
}
