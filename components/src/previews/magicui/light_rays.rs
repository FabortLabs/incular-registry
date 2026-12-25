use crate::ui::{magicui::light_rays::LightRays, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    LightRays::new().into()
}

/// Warm
pub fn warm() -> Widget {
    LightRays::new()
        .count(4)
        .color(hex(0xf9_73_15))
        .reach(1.1)
        .into()
}
