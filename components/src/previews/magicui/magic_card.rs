use crate::ui::{
    magicui::magic_card::MagicCard,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn text(title: &str, text: &str) -> Widget {
    let (title, text) = (title.to_owned(), text.to_owned());
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Column::new([
            Text::new(title.clone()).style(Theme::title(theme.foreground)),
            Text::new(text.clone()).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let card = MagicCard::new(text("Magic", "Move the pointer over this card."));
    SizedBox::new().width(320.0).child(card).into()
}

/// Colours
pub fn colors() -> Widget {
    let card = MagicCard::new(text("Seaside", "The light can have other colours."))
        .colors(hex(0x22_d3_ee), hex(0x25_63_eb))
        .radius(140.0)
        .padding(32.0);
    SizedBox::new().width(320.0).child(card).into()
}
