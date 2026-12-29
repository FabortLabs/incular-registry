use crate::ui::{theme::hex, wigggle::albums::Albums};
use incular::prelude::*;

pub fn preview() -> Widget {
    let covers = [
        ("Harbour lights", 0x007c_5cd6),
        ("Low tide", 0x003c_829a),
        ("Salt", 0x00be_123c),
        ("Night ferry", 0x004d_7c0f),
        ("Paper boats", 0x00d6_7c5c),
        ("Sandbank", 0x00ca_8a04),
    ];
    // The covers of the albums go here.
    let covers = covers.map(|(name, color)| (name, Container::new().color(hex(color))));
    Albums::new("Top albums", covers).into()
}
