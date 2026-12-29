use crate::ui::{
    bklit::dithered_area::{DitheredArea, Ramp},
    evilcharts::chart::Series,
};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

pub fn preview() -> Widget {
    let visits = Series::new("Visits", [186.0, 305.0, 237.0, 173.0, 209.0, 314.0]);
    DitheredArea::new("Visits by month", MONTHS, [visits]).into()
}

/// Two series, dense at the bottom
pub fn two() -> Widget {
    let series = [
        Series::new("Desktop", [286.0, 325.0, 337.0, 293.0, 309.0, 354.0]),
        Series::new("Mobile", [80.0, 160.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    DitheredArea::new("Visits by device", MONTHS, series)
        .ramp(Ramp::Up)
        .dot(4.0)
        .into()
}
