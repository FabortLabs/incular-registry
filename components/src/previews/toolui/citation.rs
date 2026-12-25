use crate::ui::toolui::citation::Citation;
use incular::prelude::*;

pub fn preview() -> Widget {
    Citation::new("How tides work", "example.org")
        .snippet("The moon pulls the sea towards it, which makes two high tides a day.")
        .on_open(|| {})
        .into()
}

/// Numbered
pub fn numbered() -> Widget {
    Citation::new("Tide tables for the North Sea", "tables.example")
        .number(2)
        .on_open(|| {})
        .into()
}
