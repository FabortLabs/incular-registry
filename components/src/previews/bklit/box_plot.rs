use crate::ui::bklit::box_plot::BoxPlot;
use incular::prelude::*;

pub fn preview() -> Widget {
    let times = [
        ("Search", [12.0, 14.0, 15.0, 17.0, 18.0, 21.0, 24.0, 41.0]),
        ("Upload", [22.0, 27.0, 31.0, 33.0, 38.0, 40.0, 46.0, 52.0]),
        ("Export", [18.0, 20.0, 21.0, 23.0, 24.0, 26.0, 29.0, 31.0]),
    ];
    BoxPlot::new("Response times in milliseconds", times).into()
}
