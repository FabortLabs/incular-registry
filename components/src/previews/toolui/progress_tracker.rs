use crate::ui::toolui::{
    progress_tracker::{ProgressTracker, Step},
    task_state::TaskState,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let steps = [
        Step::new("Build", TaskState::Done),
        Step::new("Test", TaskState::Running).detail("412 of 530 tests"),
        Step::new("Publish", TaskState::Pending),
    ];
    let tracker = ProgressTracker::new("Release 2.4", steps).elapsed(Duration::from_secs(163));
    SizedBox::new().width(400.0).child(tracker).into()
}
