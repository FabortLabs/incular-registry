use crate::ui::{magicui::particles::Particles, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    Particles::new().count(140).into()
}

/// Large and few
pub fn large() -> Widget {
    Particles::new()
        .count(30)
        .size(4.0)
        .color(hex(0xf5_9e_0b))
        .into()
}
