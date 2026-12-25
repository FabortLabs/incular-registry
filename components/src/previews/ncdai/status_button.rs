use crate::ui::{
    ncdai::status_button::{StatusButton, Work},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(Work::Idle), Signal::new(false)),
        |(work, running), _| {
            let (start, run) = (work.clone(), running.clone());
            let button = StatusButton::new("Save changes", work.clone(), move || {
                start.set(Work::Busy);
                run.set(true);
            });
            // Stands in for real work.
            let (work, run) = (work.clone(), running.clone());
            let next = move || {
                let done = work.get_untracked() == Work::Busy;
                work.set(if done { Work::Done } else { Work::Idle });
                run.set(done);
            };
            timer::every(
                Duration::from_millis(1500),
                running.clone(),
                next,
                button.done("Saved"),
            )
        },
    )
}

/// Busy
pub fn busy() -> Widget {
    StatusButton::new("Save changes", Signal::new(Work::Busy), || {}).into()
}

/// Done
pub fn done() -> Widget {
    StatusButton::new("Save changes", Signal::new(Work::Done), || {})
        .done("Saved")
        .into()
}
