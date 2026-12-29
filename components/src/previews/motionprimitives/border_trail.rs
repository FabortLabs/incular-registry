use crate::ui::{
    motionprimitives::border_trail::BorderTrail,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    BorderTrail::new(card("Syncing 128 files")).into()
}

/// Color and size
pub fn color() -> Widget {
    BorderTrail::new(card("Charging"))
        .color(hex(0x16_a3_4a))
        .size(110.0)
        .width(3.0)
        .period(Duration::from_secs(3))
        .into()
}

fn card(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let text = Text::new(text).style(Theme::label(theme.foreground));
        Container::new()
            .width(240.0)
            .height(100.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(text)
            .into()
    })
    .into()
}
