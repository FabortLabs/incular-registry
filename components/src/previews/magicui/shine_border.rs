use crate::ui::{card::Card, magicui::shine_border::ShineBorder, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Join us")
        .description("There is a light on the way around this card.");
    SizedBox::new()
        .width(320.0)
        .child(ShineBorder::new(card))
        .into()
}

/// One colour
pub fn single() -> Widget {
    let card = Card::new()
        .title("New message")
        .description("Ada wrote to you.");
    let shine = ShineBorder::new(card).colors([hex(0x3b_82_f6)]).width(3.0);
    SizedBox::new().width(320.0).child(shine).into()
}
