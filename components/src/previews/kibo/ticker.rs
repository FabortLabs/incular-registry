use crate::ui::kibo::ticker::Ticker;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Ticker::new("ACME", "$175.41", 2.13),
        Ticker::new("INIT", "€18.02", -5.8),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
