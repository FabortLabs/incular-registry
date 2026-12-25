use crate::ui::{
    button::{Button, ButtonVariant},
    drawer::Drawer,
    switch::Switch,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

fn choice(label: &'static str, on: Signal<bool>) -> Widget {
    let text = Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        ExcludeSemantics::new(Text::new(label).style(Theme::text(color))).into()
    });
    Row::new([
        Widget::from(Expanded::new(text)),
        Switch::new(label, on).into(),
    ])
    .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, done) = (open.clone(), open.clone());
    let (mail, push) = (Signal::new(true), Signal::new(false));
    let drawer = Drawer::new("Notifications", open, move |_| {
        Column::new([
            choice("Email", mail.clone()),
            choice("On this device", push.clone()),
        ])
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
