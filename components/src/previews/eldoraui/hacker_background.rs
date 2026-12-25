use crate::ui::{eldoraui::hacker_background::HackerBackground, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    HackerBackground::new().into()
}

/// Colour and size
pub fn color() -> Widget {
    HackerBackground::new()
        .color(hex(0x0038_bdf8))
        .size(20.0)
        .into()
}
