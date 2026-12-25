use crate::ui::{
    magicui::dotted_map::{DottedMap, Place},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    DottedMap::new([
        Place::new("San Francisco", 37.8, -122.4),
        Place::new("São Paulo", -23.6, -46.6),
        Place::new("Lisbon", 38.7, -9.1),
        Place::new("Nairobi", -1.3, 36.8),
        Place::new("Tokyo", 35.7, 139.7),
    ])
    .into()
}

/// One place
pub fn one() -> Widget {
    DottedMap::new([Place::new("Reykjavik", 64.1, -21.9)])
        .color(hex(0xef_44_44))
        .into()
}

/// No places
pub fn plain() -> Widget {
    DottedMap::new([]).into()
}
