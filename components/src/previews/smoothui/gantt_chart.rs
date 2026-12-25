use crate::ui::{
    date::Date,
    smoothui::gantt_chart::{GanttChart, Task},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    GanttChart::new(
        "Launch plan",
        [
            Task::new("Research", day(3, 2), day(3, 11)).done(1.0),
            Task::new("Design", day(3, 9), day(3, 24)).done(0.6),
            Task::new("Build", day(3, 18), day(4, 10)).done(0.2),
            Task::new("Launch", day(4, 13), day(4, 17)),
        ],
    )
    .today(day(3, 19))
    .names(80.0)
    .into()
}
