use crate::ui::{eldoraui::flip_card::FlipCard, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let side = |text: &'static str| {
        let content = Builder::new(move |context| {
            let style = Theme::title(Theme::of(context).card_foreground);
            Center::new(Text::new(text).style(style)).into()
        });
        (text, content)
    };
    FlipCard::new(
        Signal::new(false),
        side("Capital of Iceland?"),
        side("Reykjavík"),
    )
    .into()
}
