use crate::ui::bklit::scatter_chart::ScatterChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let small = [
        [12.0, 31.0],
        [18.0, 38.0],
        [22.0, 35.0],
        [27.0, 44.0],
        [31.0, 49.0],
    ];
    let large = [
        [35.0, 42.0],
        [41.0, 55.0],
        [46.0, 51.0],
        [52.0, 63.0],
        [58.0, 60.0],
    ];
    let teams = [("Small teams", small), ("Large teams", large)];
    ScatterChart::new("Projects", "Weeks", "Tasks", teams).into()
}
