use crate::ui::{
    smoothui::transfer_dial::{Transfer, TransferDial},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

fn download(first: Transfer) -> Widget {
    Widget::with_mounted_value(
        move || {
            let running = matches!(first, Transfer::Running(_));
            (Signal::new(first), Signal::new(running))
        },
        |(transfer, running), _| {
            let (state, run) = (transfer.clone(), running.clone());
            let press = move || {
                let start = state.get_untracked() == Transfer::Waiting;
                run.set(start);
                state.set(if start {
                    Transfer::Running(0.0)
                } else {
                    Transfer::Waiting
                });
            };
            let detail = match transfer.get() {
                Transfer::Waiting => "184 MB".to_owned(),
                Transfer::Running(share) => format!("{:.0} of 184 MB", share * 184.0),
                Transfer::Done => "Saved".to_owned(),
            };
            let dial = TransferDial::new("the film", transfer.get(), press).detail(detail);
            let (state, stop) = (transfer.clone(), running.clone());
            timer::every(
                Duration::from_millis(200),
                running.clone(),
                move || {
                    if let Transfer::Running(share) = state.get_untracked() {
                        let share = share + 0.025;
                        if share >= 1.0 {
                            stop.set(false);
                            state.set(Transfer::Done);
                        } else {
                            state.set(Transfer::Running(share));
                        }
                    }
                },
                dial,
            )
        },
    )
}

pub fn preview() -> Widget {
    download(Transfer::Running(0.4))
}

/// Before the start
pub fn waiting() -> Widget {
    download(Transfer::Waiting)
}

/// When it is here
pub fn done() -> Widget {
    download(Transfer::Done)
}
