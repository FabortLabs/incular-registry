use crate::ui::{eightbit::loading_screen::LoadingScreen, timer};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(0.45_f32), Signal::new(true)),
        |(share, running), _| {
            let screen = LoadingScreen::new(
                "Loading",
                share.get(),
                [
                    "barrels can hide a door.",
                    "bats do not like light.",
                    "sell the sword you have, not the one you want.",
                ],
            );
            // It starts again, so that there is something to see.
            let more = share.clone();
            let tick = move || {
                more.update(|share| *share = if *share >= 1.0 { 0.0 } else { *share + 0.05 });
            };
            timer::every(Duration::from_millis(700), running.clone(), tick, screen)
        },
    )
}
