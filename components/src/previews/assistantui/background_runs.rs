use crate::ui::assistantui::background_runs::{BackgroundRuns, Run, RunState};
use incular::prelude::*;

pub fn preview() -> Widget {
    let runs = [
        Run::new("Compare the berths", RunState::Ready, "4 min").result("Three fit your boat"),
        Run::new("Draw the route", RunState::Running, "1 min"),
        Run::new("Fetch the old charts", RunState::Failed, "12 s").result("The archive is closed"),
    ];
    BackgroundRuns::new(runs, |_| {}).into()
}
