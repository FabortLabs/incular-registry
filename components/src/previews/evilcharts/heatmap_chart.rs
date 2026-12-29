use crate::ui::{
    date::{Date, Weekday},
    drawing::scatter,
    evilcharts::heatmap_chart::HeatmapChart,
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    chart("Commits").into()
}

/// From Monday
pub fn from_monday() -> Widget {
    chart("Orders")
        .week_start(Weekday::Monday)
        .color(hex(0x6a_4c_e2))
        .into()
}

/// Dots
pub fn dots() -> Widget {
    chart("Commits").round().color(hex(0x25_7d_e0)).into()
}

/// Levels of your own
///
/// Press a day to keep it, and press it again to let it go.
pub fn levels() -> Widget {
    chart("Minutes of sport")
        .unit("min")
        .levels([1.0, 4.0, 8.0, 11.0])
        .chosen(Signal::new(Some(40)))
        .into()
}

fn chart(label: &str) -> HeatmapChart {
    let days = (0_u16..182).map(|day| {
        let much = scatter(day) * 14.0;
        if much < 4.0 { 0.0 } else { much.floor() }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    HeatmapChart::new(label, start, days)
}
