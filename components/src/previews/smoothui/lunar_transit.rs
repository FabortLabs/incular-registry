use crate::ui::{smoothui::lunar_transit::LunarTransit, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title =
        Text::new("Totality").style(Theme::label(Color::rgba(230, 221, 255, 255)).font_size(20.0));
    LunarTransit::new(title).into()
}
