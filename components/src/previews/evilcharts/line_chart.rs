use crate::ui::evilcharts::{chart::Series, line_chart::LineChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    LineChart::new("Visitors per month", months, visitors).into()
}

/// Smooth
pub fn smooth() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    LineChart::new("Visitors per month", months, visitors)
        .smooth(true)
        .into()
}

/// One series
pub fn single() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [Series::new(
        "Visitors",
        [186.0, 305.0, 237.0, 173.0, 209.0, 214.0],
    )];
    LineChart::new("Visitors per month", months, visitors).into()
}
