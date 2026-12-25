use crate::ui::{
    timer::every,
    toolui::{
        progress_tracker::{ProgressTracker, Step},
        task_state::TaskState,
    },
};
use incular::prelude::*;
use std::time::Duration;

const TESTS: u64 = 530;

pub fn preview() -> Widget {
    let seconds = Signal::new(163_u64);
    let elapsed = seconds.clone();
    let tracker = Builder::new(move |_| {
        let seconds = elapsed.get();
        let done = (seconds * 3 - 77).min(TESTS);
        let (test, publish) = if done < TESTS {
            (TaskState::Running, TaskState::Pending)
        } else {
            (TaskState::Done, TaskState::Running)
        };
        let steps = [
            Step::new("Build", TaskState::Done),
            Step::new("Test", test).detail(format!("{done} of {TESTS} tests")),
            Step::new("Publish", publish),
        ];
        ProgressTracker::new("Release 2.4", steps)
            .elapsed(Duration::from_secs(seconds))
            .into()
    });
    let tick = move || seconds.update(|seconds| *seconds += 1);
    let tracker = SizedBox::new().width(400.0).child(tracker);
    every(Duration::from_secs(1), Signal::new(true), tick, tracker)
}
