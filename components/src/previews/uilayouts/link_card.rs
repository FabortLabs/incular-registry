use crate::ui::{theme::hex, uilayouts::link_card::LinkCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(260.0, 200.0),
        GradientStops::even(&[hex(0xe0_f2_fe), hex(0x7d_d3_fc)]),
    );
    let card = LinkCard::new(
        "Start a company",
        "Found it, issue shares and take payments.",
        "See how it works",
        Container::new().background(light),
        || {},
    );
    SizedBox::new().width(320.0).child(card).into()
}
