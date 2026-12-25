use crate::ui::{diceui::stack::Stacked, theme::Theme};
use incular::prelude::*;

/// Rest the pointer on it.
pub fn preview() -> Widget {
    let messages = [
        ("Ada wrote to you", "Can we meet at noon?"),
        ("Your build is done", "All 212 tests pass."),
        ("Update ready", "It takes a minute."),
        ("Welcome", "Good to have you here."),
    ];
    let cards = messages.map(|(title, text)| {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let words = Column::new([
                Text::new(title).style(Theme::label(theme.card_foreground)),
                Text::new(text).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            Container::new()
                .padding(EdgeInsets::symmetric(16.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius))
                        .box_shadow(Theme::elevation()),
                )
                .child(words)
                .into()
        })
    });
    SizedBox::new()
        .width(300.0)
        .child(Stacked::new(64.0, cards))
        .into()
}
