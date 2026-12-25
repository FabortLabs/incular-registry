use crate::ui::bklit::heatmap::Heatmap;
use incular::prelude::*;

pub fn preview() -> Widget {
    let hours = ["6", "9", "12", "15", "18", "21"];
    let days = [
        ("Mon", [4.0, 32.0, 41.0, 38.0, 22.0, 9.0]),
        ("Tue", [6.0, 38.0, 47.0, 44.0, 25.0, 8.0]),
        ("Wed", [5.0, 41.0, 52.0, 49.0, 28.0, 11.0]),
        ("Thu", [7.0, 36.0, 45.0, 40.0, 24.0, 12.0]),
        ("Fri", [3.0, 29.0, 33.0, 21.0, 14.0, 17.0]),
    ];
    Heatmap::new("Orders by day and hour", hours, days).into()
}
