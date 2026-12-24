use crate::ui::{aspect_ratio::AspectRatio, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = Builder::new(|context| {
        let theme = Theme::of(context);
        Container::new()
            .color(theme.muted)
            .alignment(Alignment::CENTER)
            .child(Text::new("16:9").style(Theme::label(theme.muted_foreground)))
            .into()
    });
    AspectRatio::new(16.0 / 9.0, picture).into()
}
