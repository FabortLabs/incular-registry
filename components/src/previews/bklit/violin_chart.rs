use crate::ui::bklit::violin_chart::ViolinChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let times = [
        (
            "Search",
            vec![12.0, 14.0, 15.0, 15.0, 16.0, 17.0, 18.0, 21.0, 24.0, 31.0],
        ),
        (
            "Upload",
            vec![18.0, 20.0, 21.0, 22.0, 24.0, 38.0, 40.0, 41.0, 42.0, 46.0],
        ),
        (
            "Export",
            vec![18.0, 23.0, 26.0, 28.0, 29.0, 30.0, 31.0, 33.0, 36.0, 44.0],
        ),
    ];
    ViolinChart::new("Response times in milliseconds", times).into()
}
