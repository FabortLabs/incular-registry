use crate::ui::evilcharts::{bar_chart::BarChart, chart::Series};
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let visitors = [
        Series::new("Desktop", [186.0, 305.0, 237.0, 173.0, 209.0, 214.0]),
        Series::new("Mobile", [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
    ];
    let sized = |chart: BarChart| SizedBox::new().height(2e+02).child(chart);
    Column::new([
        sized(BarChart::new("Visitors per month", months, visitors.clone())),
        sized(BarChart::stacked("All visitors per month", months, visitors)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
