use crate::ui::{
    button::{Button, ButtonVariant},
    hover_card::HoverCard,
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    HoverCard::new(
        "Ada Lovelace, mathematician, joined in December 2024",
        Button::new("@ada").variant(ButtonVariant::Link),
        |context| {
            let theme = Theme::of(context);
            Column::new([
                Widget::from(
                    Text::new("Ada Lovelace").style(Theme::label(theme.popover_foreground)),
                ),
                Text::new("Mathematician. Wrote the first program.")
                    .style(Theme::text(theme.popover_foreground))
                    .into(),
                Text::new("Joined in December 2024")
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0)
            .into()
        },
    )
    .into()
}
