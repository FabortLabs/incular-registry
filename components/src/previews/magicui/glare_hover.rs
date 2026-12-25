use crate::ui::{magicui::glare_hover::GlareHover, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Container::new()
        .width(300.0)
        .height(180.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(hex(0x18_18_1b))
                .border_radius(BorderRadius::circular(12.0)),
        )
        .child(Text::new("Point at me").style(TextStyle::new().color(Color::WHITE)));
    GlareHover::new(card).into()
}
