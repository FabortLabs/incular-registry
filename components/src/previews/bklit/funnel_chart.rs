use crate::ui::bklit::funnel_chart::FunnelChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let stages = [
        ("Visits", 12_400.0),
        ("Sign-ups", 6_800.0),
        ("Trials", 3_100.0),
        ("Paid", 1_240.0),
    ];
    FunnelChart::new("From visit to purchase", stages).into()
}
