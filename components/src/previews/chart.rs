use crate::ui::chart::{Chart, ChartCurve, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 173.0, 209.0, 214.0];
const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

pub fn preview() -> Widget {
    let series = [
        ChartSeries::bars("Visitors", DESKTOP),
        ChartSeries::line("Last year", [150.0, 220.0, 260.0, 190.0, 180.0, 230.0]).dots(),
    ];
    Chart::new("Visitors per month", MONTHS, series)
        .curve(ChartCurve::Smooth)
        .into()
}

/// Areas on each other
///
/// Press a name to hide that series.
pub fn stacked_areas() -> Widget {
    let series = [
        ChartSeries::area("Desktop", DESKTOP),
        ChartSeries::area("Mobile", MOBILE),
    ];
    Chart::new("All visitors per month", MONTHS, series)
        .curve(ChartCurve::Smooth)
        .stacked()
        .into()
}

/// Bars on each other
pub fn stacked_bars() -> Widget {
    let series = [
        ChartSeries::bars("Desktop", DESKTOP),
        ChartSeries::bars("Mobile", MOBILE),
    ];
    Chart::new("All visitors per month", MONTHS, series)
        .stacked()
        .into()
}

/// With values
pub fn values() -> Widget {
    let change = [42.0, 58.0, -24.0, 31.0, -12.0, 47.0];
    Chart::new(
        "Change per month",
        MONTHS,
        [ChartSeries::bars("Change", change)],
    )
    .values()
    .into()
}

/// Steps
pub fn steps() -> Widget {
    Chart::new(
        "Price per month",
        MONTHS,
        [ChartSeries::area(
            "Price",
            [9.0, 9.0, 12.0, 12.0, 15.0, 14.0],
        )],
    )
    .curve(ChartCurve::Step)
    .into()
}

/// Goal
///
/// A dashed line for what is planned.
pub fn goal() -> Widget {
    let series = [
        ChartSeries::bars("Sales", DESKTOP),
        ChartSeries::line("Goal", [180.0, 200.0, 220.0, 240.0, 260.0, 280.0]).dashed(),
    ];
    Chart::new("Sales and the goal", MONTHS, series).into()
}
