use crate::ui::wigggle::site_stats::SiteStats;
use incular::prelude::*;

pub fn preview() -> Widget {
    SiteStats::new("tidewaters.example")
        .row("Today", "54", 8.0)
        .row("7 days", "374", -3.0)
        .row("30 days", "1,498", 12.0)
        .row("90 days", "4,102", 2.0)
        .into()
}
