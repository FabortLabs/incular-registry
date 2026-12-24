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
