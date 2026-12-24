use crate::ui::evilcharts::{chart::Series, radar_chart::RadarChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars).into()
}
