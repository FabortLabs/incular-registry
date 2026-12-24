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
