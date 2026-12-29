use crate::ui::assistantui::score_breakdown::{Criterion, ScoreBreakdown};
use incular::prelude::*;

pub fn preview() -> Widget {
    let criteria = [
        Criterion::new("Correct", 9.2, 3.0),
        Criterion::new("Complete", 7.0, 2.0).note("Leaves out what happens offline."),
        Criterion::new("Short", 4.5, 1.0).note("Says the same thing twice."),
    ];
    ScoreBreakdown::new("Good", 10.0, criteria).into()
}
