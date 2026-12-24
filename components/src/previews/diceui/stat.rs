use crate::ui::{badge::{Badge, BadgeVariant}, diceui::stat::{Stat, Trend}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let live = Badge::new("Live").variant(BadgeVariant::Outline);
    Row::new([
        Expanded::new(
            Stat::new("Revenue", "$45,231")
                .trend(Trend::Good, "↑ 12% since March")
                .indicator(live),
        ),
        Expanded::new(
            Stat::new("Failed payments", "23")
                .trend(Trend::Bad, "↑ 4 since March")
                .description("Out of 1,204"),
        ),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(16.0)
    .into()
}
