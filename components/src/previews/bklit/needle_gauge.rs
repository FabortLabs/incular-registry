use crate::ui::{
    bklit::needle_gauge::{NeedleGauge, Zone},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let zones = [
        Zone::new(60.0, hex(0x22_c5_5e), "good"),
        Zone::new(80.0, hex(0xf5_9e_0b), "high"),
        Zone::new(100.0, hex(0xef_44_44), "too high"),
    ];
    NeedleGauge::new("Memory in use", 68.0, 0.0..=100.0)
        .unit("%")
        .zones(zones)
        .into()
}

/// Filled up to the needle
pub fn speed() -> Widget {
    NeedleGauge::new("Speed", 86.0, 0.0..=180.0)
        .unit(" km/h")
        .steps(6)
        .into()
}
