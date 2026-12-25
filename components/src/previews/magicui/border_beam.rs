use crate::ui::{card::Card, magicui::border_beam::BorderBeam, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Now playing")
        .description("The light goes around as long as the music does.");
    SizedBox::new()
        .width(320.0)
        .child(BorderBeam::new(card).length(200.0))
        .into()
}

/// Colours
pub fn colors() -> Widget {
    let card = Card::new()
        .title("Uploading")
        .description("The other way around, in two colours.");
    let beam = BorderBeam::new(card)
        .colors(hex(0x22_d3_ee), hex(0x25_63_eb))
        .reverse(true);
    SizedBox::new().width(320.0).child(beam).into()
}
