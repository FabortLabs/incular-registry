use crate::ui::{
    shopping_cart::{CartLine, ShoppingCart},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = |color| Container::new().color(hex(color));
    show([
        CartLine::new(1, "Wool sweater", 6_400)
            .detail("Navy, medium")
            .picture(picture(0x1e_3a_8a)),
        CartLine::new(2, "Deck shoes", 4_250)
            .detail("Sand, 42")
            .amount(2)
            .picture(picture(0xd6_b8_85)),
    ])
}

/// Empty
pub fn empty() -> Widget {
    show([])
}

fn show(lines: impl IntoIterator<Item = CartLine>) -> Widget {
    let lines = Signal::new(lines.into_iter().collect());
    let cart = ShoppingCart::new(lines, || {}).delivery(690, Some(20_000));
    SizedBox::new().width(380.0).child(cart).into()
}
