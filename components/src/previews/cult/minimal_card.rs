use crate::ui::{cult::minimal_card::MinimalCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(280.0, 170.0),
        GradientStops::even(&[hex(0x5b_7f_d9), hex(0xf2_a6_8c)]),
    );
    let card = MinimalCard::new("Evening by the lake", "Twelve photos from last week.")
        .picture(Container::new().background(sky));
    SizedBox::new().width(300.0).child(card).into()
}
