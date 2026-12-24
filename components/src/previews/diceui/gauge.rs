use crate::ui::diceui::gauge::Gauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        Gauge::new("Speed", 85.0, 0.0, 140.0),
        Gauge::new("Battery", 62.0, 0.0, 100.0).angles(0.0, 360.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(40.0)
    .into()
}
