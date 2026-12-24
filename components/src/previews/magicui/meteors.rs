use crate::ui::{magicui::meteors::Meteors, theme::Theme};
use incular::{config::StackFit, prelude::*};

pub fn preview() -> Widget {
    let title = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(28.0);
        Center::new(Text::new("Meteors").style(style)).into()
    });
    Stack::new([Widget::from(Meteors::new().count(30)), title.into()])
        .fit(StackFit::Expand)
        .into()
}
