use crate::ui::{
    fancy::pixel_trail::PixelTrail,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};
use std::time::Duration;

pub fn preview() -> Widget {
    PixelTrail::new(area("Draw with the pointer")).into()
}

/// Dots
pub fn dots() -> Widget {
    PixelTrail::new(area("Large and slow"))
        .size(40.0)
        .round(true)
        .color(hex(0x00f9_7316))
        .life(Duration::from_millis(1500))
        .into()
}

fn area(words: &'static str) -> Widget {
    Builder::new(move |context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        Container::new()
            .width(384.0)
            .height(192.0)
            .alignment(Alignment::CENTER)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(Text::new(words).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}
