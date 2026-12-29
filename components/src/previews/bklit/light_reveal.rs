use crate::ui::replay::Replay;
use crate::ui::{
    bklit::light_reveal::LightReveal,
    evilcharts::{bar_chart::BarChart, chart::Series},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Replay::new(|| {
        let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
        let sales = Series::new("Sales", [186.0, 305.0, 237.0, 273.0, 209.0, 314.0]);
        LightReveal::new(BarChart::new("Sales by month", months, [sales]))
    })
    .into()
}
