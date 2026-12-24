use crate::ui::magicui::number_ticker::NumberTicker;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        NumberTicker::new(12_480.0).size(56.0),
        NumberTicker::new(98.6).decimals(1).suffix("% uptime"),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
