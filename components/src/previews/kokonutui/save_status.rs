use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    countdown::pause,
    kokonutui::save_status::{SaveState, SaveStatus},
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let state = Signal::new(SaveState::Saved("just now".into()));
    Builder::new(move |_| {
        let status = SaveStatus::new(state.get());
        // Your app saves; here, a pause stands in for it.
        let wait = |next: SaveState, status| {
            let state = state.clone();
            pause(Duration::from_secs(1), status, move || {
                state.set(next.clone());
            })
        };
        let status = match state.get() {
            SaveState::Unsaved => wait(SaveState::Saving, status),
            SaveState::Saving => wait(SaveState::Saved("just now".into()), status),
            _ => status.into(),
        };
        let edited = state.clone();
        let edit = Button::new("Edit")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                edited.set(SaveState::Unsaved);
            });
        Row::new([status, edit.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}

/// Unsaved
pub fn unsaved() -> Widget {
    SaveStatus::new(SaveState::Unsaved).into()
}

/// Saving
pub fn saving() -> Widget {
    SaveStatus::new(SaveState::Saving).into()
}

/// Failed
///
/// With a way to try again.
pub fn failed() -> Widget {
    SaveStatus::new(SaveState::Failed).on_retry(|| {}).into()
}
