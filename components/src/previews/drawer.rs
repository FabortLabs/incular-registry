use crate::ui::{
    button::{Button, ButtonVariant},
    drawer::Drawer,
    switch::Switch,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, done) = (open.clone(), open.clone());
    let (mail, push) = (Signal::new(true), Signal::new(false));
    let drawer = Drawer::new("Notifications", open, move |_| {
        Column::new([
            Widget::from(Switch::new("Email", mail.clone())),
            Switch::new("Push", push.clone()).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .into()
    })
    .description("Choose how we reach you.")
    .actions(move || {
        let done = done.clone();
        vec![
            Button::new("Done")
                .on_press(move || {
                    done.set(false);
                })
                .into(),
        ]
    });
    Row::new([
        Widget::from(
            Button::new("Notifications")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        drawer.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
