use crate::ui::{collapsible::Collapsible, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    Collapsible::new("Advanced settings", open, || {
        Builder::new(|context| {
            Text::new("These change how the project is built. Most projects never need them.")
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
    .into()
}
