use crate::ui::{
    ncdai::foldable::Foldable,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn example(open: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(open),
        |open, context| {
            let theme = Theme::of(context);
            let page = |text: &str, color, ink| {
                let text = Text::new(text)
                    .style(Theme::title(ink).font_size(22.0))
                    .align(TextAlign::Center);
                Container::new()
                    .color(color)
                    .padding(EdgeInsets::all(20.0))
                    .alignment(Alignment::CENTER)
                    .child(text)
            };
            Foldable::new(
                "Invitation",
                open.clone(),
                page("You are invited", hex(0x1d_4e_89), Color::WHITE),
                page("Saturday, 6 June", theme.card, theme.card_foreground),
                page(
                    "Garden House, from seven",
                    theme.card,
                    theme.card_foreground,
                ),
            )
            .into()
        },
    )
}

/// Drag it to the left, or press it.
pub fn preview() -> Widget {
    example(false)
}

/// Open
pub fn open() -> Widget {
    example(true)
}
