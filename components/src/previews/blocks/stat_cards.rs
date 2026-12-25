use crate::ui::{
    blocks::stat_cards::StatCards,
    diceui::stat::{Stat, Trend},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cards = StatCards::new([
        Stat::new("Revenue", "$12,480")
            .trend(Trend::Good, "↑ 12.5% since May")
            .description("More people stayed"),
        Stat::new("New customers", "1,234")
            .trend(Trend::Bad, "↓ 20% since May")
            .description("Fewer came from search"),
        Stat::new("Active accounts", "45,678")
            .trend(Trend::Good, "↑ 8.1% since May")
            .description("The most so far"),
        Stat::new("Growth", "4.5%")
            .trend(Trend::Neutral, "The same as in May")
            .description("As planned"),
    ]);
    Padding::new(EdgeInsets::all(24.0), cards).into()
}

/// Two cards
///
/// They share the width.
pub fn fewer() -> Widget {
    let cards = StatCards::new([
        Stat::new("Open tickets", "18").trend(Trend::Good, "↓ 6 since Monday"),
        Stat::new("Time to the first answer", "42 min").trend(Trend::Bad, "↑ 9 min since Monday"),
    ]);
    Padding::new(EdgeInsets::all(24.0), cards).into()
}
