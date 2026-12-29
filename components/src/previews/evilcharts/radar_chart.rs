use crate::ui::evilcharts::{
    chart::Series,
    radar_chart::{RadarChart, RadarWeb},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    chart().into()
}

/// Circles and dots
pub fn circles() -> Widget {
    chart().web(RadarWeb::Circles).dots().into()
}

/// Lines
pub fn lines() -> Widget {
    chart().web(RadarWeb::Rings).lines().into()
}

/// Glowing
pub fn glowing() -> Widget {
    chart().web(RadarWeb::Spokes).lines().glows().into()
}

fn chart() -> RadarChart {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars)
}
