use crate::ui::{kokonutui::liquid_gauge::LiquidGauge, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(62),
        |percent, _| LiquidGauge::new("Water drunk today", percent.clone()).into(),
    )
}

/// Only to read
pub fn read_only() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(28),
        |percent, _| {
            LiquidGauge::new("Fuel", percent.clone())
                .read_only(true)
                .color(hex(0x00f5_9e0b))
                .size(Size::new(110.0, 160.0))
                .into()
        },
    )
}
