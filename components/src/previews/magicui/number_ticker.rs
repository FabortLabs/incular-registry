use crate::ui::magicui::number_ticker::NumberTicker;
use incular::prelude::*;

pub fn preview() -> Widget {
    NumberTicker::new(12_480.0).size(56.0).into()
}

/// Decimals and a unit
pub fn decimals() -> Widget {
    NumberTicker::new(98.6)
        .decimals(1)
        .suffix("% uptime")
        .into()
}

/// Counting down
pub fn down() -> Widget {
    NumberTicker::new(0.0).start(100.0).into()
}
