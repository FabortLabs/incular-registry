use crate::ui::{resizable::Resizable, theme::Theme};
use incular::prelude::*;

fn pane(title: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Center::new(Text::new(title).style(Theme::label(theme.foreground))).into()
    })
    .into()
}

pub fn preview() -> Widget {
    let fraction = Signal::new(0.35);
    Container::new()
        .width(400.0)
        .height(200.0)
        .child(Resizable::new(
            "Sidebar width",
            fraction,
            pane("Sidebar"),
            pane("Content"),
        ))
        .into()
}

/// Vertical
///
/// One above the other.
pub fn vertical() -> Widget {
    let split = Resizable::new(
        "Editor height",
        Signal::new(0.6),
        pane("Editor"),
        pane("Terminal"),
    )
    .vertical();
    SizedBox::new()
        .width(400.0)
        .height(220.0)
        .child(split)
        .into()
}

/// Smallest sizes
///
/// Neither side gets smaller than `minimum`, in pixels.
pub fn minimum() -> Widget {
    let split = Resizable::new(
        "List width",
        Signal::new(0.5),
        pane("At least 120"),
        pane("At least 160"),
    )
    .minimum(120.0, 160.0);
    SizedBox::new()
        .width(400.0)
        .height(160.0)
        .child(split)
        .into()
}
