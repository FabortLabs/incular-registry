use crate::ui::smoothui::polar_chart::PolarChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    PolarChart::new(
        "Wind by direction, days",
        [
            ("North", 8.0),
            ("East", 14.0),
            ("South", 5.0),
            ("West", 19.0),
            ("Calm", 11.0),
        ],
    )
    .into()
}
