use crate::ui::{magicui::circular_progress::CircularProgress, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    CircularProgress::new("Disk space used", 0.68).into()
}

/// Size and colour
pub fn style() -> Widget {
    CircularProgress::new("Memory used", 0.25)
        .size(96.0)
        .color(hex(0x25_63_eb))
        .into()
}
