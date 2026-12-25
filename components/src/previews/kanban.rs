use crate::ui::{kanban::Kanban, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cards = [
        vec!["Dark mode", "Export"],
        vec!["Search"],
        vec!["Sign in", "Profiles"],
    ];
    Kanban::new(
        ["To do", "Doing", "Done"],
        Signal::new(cards.to_vec()),
        ToString::to_string,
        |card| {
            let card = *card;
            Builder::new(move |context| {
                let color = Theme::of(context).foreground;
                Text::new(card).style(Theme::text(color)).into()
            })
            .into()
        },
    )
    .into()
}
