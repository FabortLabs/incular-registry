use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    motionprimitives::tilt::Tilt,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    widgets::BuildContext,
};

pub fn preview() -> Widget {
    example(false)
}

/// Pressed down
pub fn away() -> Widget {
    example(true)
}

fn example(away: bool) -> Widget {
    Builder::new(move |context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let picture = Container::new()
            .width(260.0)
            .height(140.0)
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(260.0, 140.0),
                GradientStops::even(&[hex(0x001e_3a8a), hex(0x00f4_72b6)]),
            ));
        let words = Column::new([
            Text::new("Harbour at dusk").style(Theme::label(theme.card_foreground)),
            Text::new("Oil on canvas, 1912").style(Theme::small(theme.muted_foreground)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let visit = Button::new("Visit")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small);
        let words = Row::new([Expanded::new(words).into(), Widget::from(visit)]);
        let words = Padding::new(EdgeInsets::all(14.0), words);
        let card = Column::new([Widget::from(picture), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let card = Container::new()
            .width(260.0)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border)),
            )
            .child(card);
        Tilt::new(card).away(away).into()
    })
    .into()
}
