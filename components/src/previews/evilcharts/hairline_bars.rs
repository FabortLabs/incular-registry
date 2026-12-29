use crate::ui::{drawing::scatter, evilcharts::hairline_bars::HairlineBars};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let sales = (0_u16..).zip(days.into_iter().cycle().take(14));
    let sales = sales.map(|(place, day)| (day, scatter(place).mul_add(600.0, 300.0).round()));
    HairlineBars::new("Sales per day", sales).into()
}
