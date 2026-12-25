use crate::ui::{
    badge::{Badge, BadgeVariant},
    diceui::stat::{Stat, Trend},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Stat::new("Revenue", "$45,231")
        .trend(Trend::Good, "↑ 12% since March")
        .into()
}

/// Bad news
///
/// More is not always better: you say which it is.
pub fn bad() -> Widget {
    Stat::new("Failed payments", "23")
        .trend(Trend::Bad, "↑ 4 since March")
        .description("Out of 1,204")
        .into()
}

/// Indicator
pub fn indicator() -> Widget {
    let live = Badge::new("Live").variant(BadgeVariant::Outline);
    Stat::new("People here now", "318").indicator(live).into()
}
