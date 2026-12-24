use crate::ui::{magicui::ripple::Ripple, theme::Theme};
use incular::{config::StackFit, prelude::*};

pub fn preview() -> Widget {
    let title = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground);
        Center::new(Text::new("Listening…").style(style)).into()
    });
    Stack::new([
        Widget::from(Ripple::new().diameter(110.0).step(50.0)),
        title.into(),
    ])
    .fit(StackFit::Expand)
    .into()
}
