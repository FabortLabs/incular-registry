use crate::ui::{
    cult::folded_card::FoldedCard,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn words(color: Option<Color>) -> Widget {
    let text = Builder::new(move |context| {
        let theme = Theme::of(context);
        let color = color.unwrap_or(theme.card_foreground);
        Column::new([
            Text::new("Buy bread").style(Theme::title(color)),
            Text::new("And ask about the oven.").style(Theme::text(color)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0)
        .into()
    });
    Container::new()
        .width(220.0)
        .height(140.0)
        .padding(EdgeInsets::all(20.0))
        .child(Align::new(Alignment::BOTTOM_LEFT, text))
        .into()
}

pub fn preview() -> Widget {
    FoldedCard::new(words(None)).into()
}

/// Colour
pub fn color() -> Widget {
    FoldedCard::new(words(Some(hex(0x42_20_06))))
        .color(hex(0xfe_f0_8a))
        .fold(44.0)
        .into()
}
