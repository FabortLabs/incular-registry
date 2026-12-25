use crate::ui::{spinner::Spinner, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    Spinner::new("Loading messages").into()
}

/// Sizes
pub fn sizes() -> Widget {
    Row::new([
        Spinner::new("Loading messages").size(16.0),
        Spinner::new("Loading files"),
        Spinner::new("Loading photos").size(32.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}

/// Colour
pub fn color() -> Widget {
    Spinner::new("Syncing")
        .color(hex(0x25_63_eb))
        .size(24.0)
        .into()
}
