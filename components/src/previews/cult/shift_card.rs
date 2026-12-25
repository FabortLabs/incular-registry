use crate::ui::{cult::shift_card::ShiftCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let picture = Container::new().color(hex(0x2f_6f_73));
    ShiftCard::new(
        "Forest cabin",
        "Two rooms, a stove and a lake at the door. Open from May to October.",
        picture,
        || {},
    )
    .into()
}
