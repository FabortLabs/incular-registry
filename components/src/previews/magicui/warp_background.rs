use crate::ui::{card::Card, magicui::warp_background::WarpBackground, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Ready to jump")
        .description("The way ahead is clear.");
    WarpBackground::new(SizedBox::new().width(240.0).child(card)).into()
}

/// Many beams
pub fn many() -> Widget {
    let card = Card::new()
        .title("Busy road")
        .description("Everyone goes home.");
    WarpBackground::new(SizedBox::new().width(240.0).child(card))
        .beams(32)
        .depth(80.0)
        .colors(hex(0xf5_9e_0b), hex(0xef_44_44))
        .into()
}
