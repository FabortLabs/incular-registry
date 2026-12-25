use crate::ui::{kokonutui::caustics_background::CausticsBackground, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title = Text::new("Deep end").style(Theme::title(Color::WHITE).font_size(36.0));
    SizedBox::new()
        .width(432.0)
        .height(260.0)
        .child(CausticsBackground::new(title))
        .into()
}
