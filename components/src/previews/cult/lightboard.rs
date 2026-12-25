use crate::ui::{cult::lightboard::Lightboard, theme::hex};
use incular::prelude::*;

/// Drag over it to light lamps. A double click puts them out.
pub fn preview() -> Widget {
    let board = Lightboard::new("Hello, Rust ♥");
    SizedBox::new().width(400.0).child(board).into()
}

/// Colour and speed
pub fn color() -> Widget {
    let board = Lightboard::new("Platform 9: 12 minutes late")
        .color(hex(0x4a_de_80))
        .speed(24.0);
    SizedBox::new().width(400.0).child(board).into()
}
