use crate::ui::{smoothui::peelable_sticker::PeelableSticker, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |peeled, context| {
            let theme = Theme::of(context);
            let front = Container::new()
                .color(Color::rgba(249, 115, 22, 255))
                .alignment(Alignment::CENTER)
                .child(
                    Text::new("20% off")
                        .style(Theme::title(Color::rgba(67, 20, 7, 255)).font_size(38.0)),
                );
            let under = Container::new()
                .color(theme.muted)
                .alignment(Alignment::CENTER)
                .child(Text::new("PEEL-20-NOW").style(Theme::title(theme.foreground)));
            let size = Size::new(240.0, 170.0);
            PeelableSticker::new("the sticker", front, size, under, peeled.clone()).into()
        },
    )
}
