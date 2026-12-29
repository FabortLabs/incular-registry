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

/// Thickness
pub fn thickness() -> Widget {
    let plans = [("Free", 412.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .size(160.0)
        .thickness(16.0)
        .into()
}

/// Names beside it
pub fn named() -> Widget {
    let plans = [
        ("Free", 212.0),
        ("Team", 188.0),
        ("Company", 144.0),
        ("School", 90.0),
    ];
    PieChart::new("Customers by plan", plans).named().into()
}

/// Apart and glowing
pub fn glowing() -> Widget {
    let plans = [("Free", 212.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .thickness(18.0)
        .gap(10.0)
        .glows()
        .into()
}

/// Full
pub fn full() -> Widget {
    let plans = [("Free", 212.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .thickness(90.0)
        .into()
}
