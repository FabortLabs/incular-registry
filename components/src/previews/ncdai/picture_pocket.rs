use crate::ui::{ncdai::picture_pocket::PicturePocket, theme::hex};
use incular::prelude::*;

/// Pull a card out.
pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(hex(color));
    let cards = [picture(0x94_a3_b8), picture(0x33_41_55)];
    PicturePocket::new("Holiday pictures", "JPG", cards).into()
}
