use crate::ui::{
    button::{Button, ButtonVariant},
    progress::Progress,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Progress::new("Uploading photos", 0.6).into()
}

/// Controlled
///
/// It moves to each new value.
pub fn controlled() -> Widget {
    let done = Signal::new(0.3_f32);
    let more = done.clone();
    Column::new([
        Widget::from(Builder::new(move |_| {
            Progress::new("Installing", done.get()).into()
        })),
        Button::new("Go on")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                more.update(|done| {
                    *done = if *done < 1.0 {
                        (*done + 0.2).min(1.0)
                    } else {
                        0.0
                    }
                });
            })
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
