use crate::ui::{bklit::brush_chart::BrushChart, evilcharts::chart::Series};
use incular::prelude::*;

/// Drag the ends of the slider.
pub fn preview() -> Widget {
    let days = (1..=60).map(|day| format!("Day {day}"));
    let visits = |seed: f32| {
        (1_u8..=60).map(move |day| {
            let day = f32::from(day);
            day.mul_add(0.4, seed)
                .sin()
                .mul_add(18.0, (day * 0.13).cos().mul_add(25.0, 80.0 + day))
                .round()
        })
    };
    let series = [
        Series::new("Visitors", visits(0.0)),
        Series::new("Buyers", visits(2.0).map(|visits| (visits * 0.4).round())),
    ];
    BrushChart::new(
        "Visitors and buyers",
        days,
        series,
        Signal::new((14.0, 34.0)),
    )
    .into()
}
