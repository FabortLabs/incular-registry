use crate::ui::{diceui::circular_progress::CircularProgress, theme::hex, timer::every};
use incular::prelude::*;
use std::time::Duration;

fn row(rings: impl IntoIterator<Item = CircularProgress>) -> Widget {
    Row::new(rings)
        .main_axis_size(MainAxisSize::Min)
        .spacing(24.0)
        .into()
}

/// An upload that goes on, and begins again.
pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(0.64_f32), Signal::new(true)),
        |(share, running), _| {
            let ring = CircularProgress::new("Uploading", Some(share.get()))
                .size(96.0)
                .thickness(8.0);
            let share = share.clone();
            let go = move || {
                share.update(|share| {
                    *share = if *share < 1.0 {
                        (*share + 0.04).min(1.0)
                    } else {
                        0.0
                    }
                });
            };
            every(Duration::from_millis(500), running.clone(), go, ring)
        },
    )
}

/// Colors
pub fn colors() -> Widget {
    row([
        CircularProgress::new("Storage", Some(0.35)).color(hex(0x0022_c55e)),
        CircularProgress::new("Memory", Some(0.7)).color(hex(0x00f5_9e0b)),
        CircularProgress::new("Battery used", Some(0.92)).color(hex(0x00ef_4444)),
    ])
}

/// Unknown progress
pub fn waiting() -> Widget {
    row([
        CircularProgress::new("Loading", None)
            .size(24.0)
            .thickness(3.0),
        CircularProgress::new("Loading more", None),
    ])
}
