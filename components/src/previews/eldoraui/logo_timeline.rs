use crate::ui::{
    eldoraui::logo_timeline::{LogoTimeline, Traveller},
    icons::lucide,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    example(false)
}

/// Only while the pointer is here
pub fn on_hover() -> Widget {
    example(true)
}

fn example(on_hover: bool) -> Widget {
    let stops = [
        ("Harbour", 0, 0.3, lucide::HOUSE),
        ("Post", 0, 0.8, lucide::SEND),
        ("Library", 1, 0.55, lucide::BOOK_OPEN),
        ("Museum", 1, 0.1, lucide::PALETTE),
        ("Market", 2, 0.4, lucide::SHOPPING_CART),
        ("Launch pad", 2, 0.9, lucide::ROCKET),
    ];
    let stops = stops.map(|(name, row, start, icon)| {
        Traveller::new(name, row, start, move |color| vector(icon, 16.0, color))
    });
    LogoTimeline::new("All over town", stops)
        .on_hover(on_hover)
        .into()
}
