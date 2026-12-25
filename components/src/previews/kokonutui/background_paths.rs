use crate::ui::{
    kokonutui::background_paths::BackgroundPaths,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::from(Builder::new(|context: &BuildContext<'_>| {
        let words = Text::new("Background paths");
        let words = words.style(Theme::title(Theme::of(context).foreground));
        lines(BackgroundPaths::new(), Center::new(words).into())
    }))
}

/// Colour and number
pub fn color() -> Widget {
    let few = BackgroundPaths::new().color(hex(0x0063_66f1)).lines(14);
    lines(few, SizedBox::shrink().into())
}

fn lines(lines: BackgroundPaths, over: Widget) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new([
            Positioned::fill(lines),
            Positioned::fill(over),
        ]))
        .into()
}
