use crate::ui::bklit::glass_bars::GlassBars;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 186.0),
        ("February", 305.0),
        ("March", 237.0),
        ("April", 273.0),
        ("May", 209.0),
        ("June", 314.0),
        ("July", 262.0),
    ];
    GlassBars::new("Sales by month", months).into()
}

/// The last value still changes
pub fn live() -> Widget {
    let days = [
        ("Monday", 42.0),
        ("Tuesday", 51.0),
        ("Wednesday", 47.0),
        ("Thursday", 63.0),
        ("Friday", 38.0),
    ];
    GlassBars::new("Visitors this week", days)
        .color(Color::rgba(0x7c, 0x3a, 0xed, 0xff))
        .live(4)
        .into()
}
