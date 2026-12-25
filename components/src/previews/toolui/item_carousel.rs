use crate::ui::toolui::item_carousel::{CarouselItem, ItemCarousel};
use incular::prelude::*;

pub fn preview() -> Widget {
    let item = |name: &str, detail: &str, color: Color| {
        CarouselItem::new(name, detail, Container::new().color(color))
    };
    ItemCarousel::new(
        "Lamps under €100",
        "Add to cart",
        [
            item("Low Moon", "€48, brass", Color::rgba(253, 224, 71, 255)),
            item("Reed", "€72, oak", Color::rgba(134, 239, 172, 255)),
            item("Pebble", "€35, stone", Color::rgba(165, 180, 252, 255)),
            item("Harbour", "€89, steel", Color::rgba(125, 211, 252, 255)),
            item("Ember", "€64, copper", Color::rgba(253, 186, 116, 255)),
        ],
        |_| {},
    )
    .into()
}
