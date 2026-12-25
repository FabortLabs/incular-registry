use crate::ui::toolui::citation::Citation;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Citation::new("How tides work", "example.org")
            .number(1)
            .snippet("The moon pulls the sea towards it, which makes two high tides a day.")
            .on_open(|| {}),
        Citation::new("Tide tables for the North Sea", "tables.example")
            .number(2)
            .on_open(|| {}),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(12.0)
    .into()
}
