use crate::ui::evilcharts::{chart::number, trace_bars::TraceBars};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 342.0),
        ("February", 676.0),
        ("March", 512.0),
        ("April", 629.0),
        ("May", 458.0),
        ("June", 781.0),
        ("July", 394.0),
        ("August", 924.0),
        ("September", 647.0),
        ("October", 532.0),
        ("November", 803.0),
        ("December", 271.0),
    ];
    TraceBars::new("Sales per month", "[sales]", months)
        .written(|value| format!("${}", number(value)))
        .into()
}
