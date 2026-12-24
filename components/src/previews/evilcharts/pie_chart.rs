use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let browsers = [
        ("Chrome", 275.0),
        ("Safari", 200.0),
        ("Firefox", 187.0),
        ("Edge", 173.0),
    ];
    PieChart::new("Visitors by browser", browsers)
        .center("835", "visitors")
        .into()
}
