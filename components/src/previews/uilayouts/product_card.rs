use crate::ui::{theme::hex, uilayouts::product_card::ProductCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(300.0, 200.0),
        GradientStops::even(&[hex(0xfe_d7_aa), hex(0xf9_73_17)]),
    );
    let card = ProductCard::new(
        "Harbour lamp",
        "€48",
        "Brass, with two metres of cord.",
        Container::new().background(light),
        Signal::new(true),
        || {},
    );
    SizedBox::new().width(300.0).child(card).into()
}
