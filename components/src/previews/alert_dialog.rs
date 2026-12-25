use crate::ui::{
    alert_dialog::AlertDialog,
    button::{Button, ButtonVariant},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Delete account")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Delete your account?",
            "Your files and settings are removed for good.",
            open,
            || {},
        )
        .confirm("Delete")
        .destructive()
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}

/// Basic
///
/// The question, what follows from it, and two answers.
pub fn basic() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Publish")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Publish this page?",
            "Everyone with the link can read it.",
            open,
            || {},
        )
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}

/// Your own answers
///
/// `confirm` and `cancel` name the buttons after what they do.
pub fn answers() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    Row::new([
        Widget::from(
            Button::new("Close the editor")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        AlertDialog::new(
            "Save your changes?",
            "They are lost if you leave without saving.",
            open,
            || {},
        )
        .confirm("Save")
        .cancel("Keep editing")
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
