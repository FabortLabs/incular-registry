use crate::ui::{magicui::pointer::Pointer, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

fn field(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(360.0)
            .height(180.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new(text).style(Theme::text(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Pointer::new(field("Move over here")).label("Ada").into()
}

/// Smooth
///
/// The arrow glides after the mouse.
pub fn smooth() -> Widget {
    Pointer::new(field("Slowly"))
        .lag(Duration::from_millis(250))
        .into()
}
