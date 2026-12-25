use crate::ui::{
    kokonutui::connect_app::{ConnectApp, ConnectState, Permission},
    theme::{Theme, hex},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn logo() -> Widget {
    let letter = Text::new("K").style(Theme::label(Color::WHITE));
    Container::new()
        .width(36.0)
        .height(36.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(hex(0x0043_38ca))
                .border_radius(BorderRadius::circular(8.0)),
        )
        .child(letter)
        .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new(ConnectState::Asking),
                Signal::new(false),
                [Signal::new(true), Signal::new(false)],
            )
        },
        |(state, busy, [write, delete]), _| {
            let (ask, start) = (state.clone(), busy.clone());
            let permissions = [
                Permission::needed("See your calendars"),
                Permission::optional("Add events", write.clone()),
                Permission::optional("Delete events", delete.clone()),
            ];
            let card = ConnectApp::new("Kalender", logo(), permissions, move || {
                ask.set(ConnectState::Connecting);
                start.set(true);
            });
            let card = card.state(state.get()).on_decline(|| {});
            let card = SizedBox::new().width(340.0).child(card);
            // Stands in for signing in there.
            let (done, stop) = (state.clone(), busy.clone());
            let tick = move || {
                stop.set(false);
                done.set(ConnectState::Connected);
            };
            every(Duration::from_millis(1500), busy.clone(), tick, card)
        },
    )
}
