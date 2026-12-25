use crate::ui::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
    input::Input,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new("Delete project?", open.clone())
        .description("This removes the project and its files. It cannot be undone.")
        .actions(move || {
            let (cancel, delete) = (open.clone(), open.clone());
            vec![
                Button::new("Cancel")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        cancel.set(false);
                    })
                    .into(),
                Button::new("Delete")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || {
                        delete.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(Button::new("Delete project").on_press(move || {
            show.set(true);
        })),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}

/// Content
///
/// Anything can be between the description and the actions, such as a field.
pub fn content() -> Widget {
    let open = Signal::new(false);
    let (show, save) = (open.clone(), open.clone());
    let name = TextEditingController::with_text("Untitled");
    let dialog = Dialog::new("Rename the file", open)
        .content(move |_| Input::new("Name", name.clone()).into())
        .actions(move || {
            let save = save.clone();
            vec![
                Button::new("Rename")
                    .on_press(move || {
                        save.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(
            Button::new("Rename")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}

/// Has to be answered
///
/// With `dismissible(false)` neither Escape nor a click outside closes it.
pub fn required() -> Widget {
    let open = Signal::new(false);
    let (show, accept) = (open.clone(), open.clone());
    let dialog = Dialog::new("The terms have changed", open)
        .description("Accept them to go on.")
        .dismissible(false)
        .actions(move || {
            let accept = accept.clone();
            vec![
                Button::new("Accept")
                    .on_press(move || {
                        accept.set(false);
                    })
                    .into(),
            ]
        });
    Row::new([
        Widget::from(
            Button::new("Go on")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        dialog.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
