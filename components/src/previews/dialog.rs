use crate::ui::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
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
