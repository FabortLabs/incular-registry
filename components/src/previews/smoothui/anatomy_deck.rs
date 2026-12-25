use crate::ui::{button::Button, smoothui::anatomy_deck::AnatomyDeck, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(true),
        |open, context| {
            let theme = Theme::of(context);
            let sheet = |color: Color| {
                Container::new().decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(12.0)),
                )
            };
            let words = Column::new([
                Text::new("Upgrade").style(Theme::title(theme.foreground)),
                Text::new("Keep every version").style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center);
            let button = Align::new(Alignment::new(0.0, 0.7), Button::new("Continue"));
            let words = Align::new(Alignment::new(0.0, -0.6), words);
            AnatomyDeck::new(
                "A card, in layers",
                Size::new(180.0, 160.0),
                [
                    ("Shadow", Widget::from(sheet(Color::rgba(99, 102, 241, 70)))),
                    ("Surface", sheet(theme.card).into()),
                    ("Button", button.into()),
                    ("Words", words.into()),
                ],
                open.clone(),
            )
            .into()
        },
    )
}
