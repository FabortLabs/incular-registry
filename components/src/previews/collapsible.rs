use crate::ui::{badge::Badge, collapsible::Collapsible, theme::Theme};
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

/// Closed at first
pub fn closed() -> Widget {
    let open = Signal::new(false);
    Collapsible::new("Show the details", open, || {
        Badge::new("Here they are").into()
    })
    .into()
}

/// Disabled
pub fn disabled() -> Widget {
    let open = Signal::new(false);
    Collapsible::new("Needs a paid plan", open, || SizedBox::shrink().into())
        .enabled(false)
        .into()
}
