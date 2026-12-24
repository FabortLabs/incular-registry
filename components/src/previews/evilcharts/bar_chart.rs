use crate::ui::evilcharts::{bar_chart::BarChart, chart::Series};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    Column::new([
        Expanded::new(BarChart::new("Visitors per month", months, visitors.clone())),
        Expanded::new(BarChart::stacked("All visitors per month", months, visitors)),
    ])
    .spacing(24.0)
    .into()
}
