use crate::ui::{cult::logo_carousel::LogoCarousel, icons::lucide, theme::Theme, vector::vector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let logos = [
            (lucide::ROCKET, "Launch"),
            (lucide::MAP, "Atlas"),
            (lucide::PALETTE, "Tint"),
            (lucide::BOT, "Robo"),
            (lucide::CLOCK, "Tick"),
            (lucide::BOOK_OPEN, "Folio"),
        ];
        let logos = logos.map(|(icon, name)| {
            Row::new([
                vector(icon, 20.0, theme.muted_foreground),
                Text::new(name)
                    .style(Theme::label(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
        });
        LogoCarousel::new("Used by Launch, Atlas, Tint, Robo, Tick and Folio", logos).into()
    })
    .into()
}
