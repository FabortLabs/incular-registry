use crate::ui::{date::Date, kibo::contribution_graph::ContributionGraph};
use incular::prelude::*;

pub fn preview() -> Widget {
    let counts = (0_u32..210).map(|day| {
        let busy = day * 7 % 11;
        if day % 7 < 5 && busy > 2 { busy } else { 0 }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    ContributionGraph::new(start, counts).into()
}
