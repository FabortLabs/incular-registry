use crate::ui::evilcharts::radial_chart::RadialChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let goals = [("Move", 82.0), ("Exercise", 64.0), ("Stand", 91.0)];
    RadialChart::new("Goals reached today, in percent", 100.0, goals).into()
}
