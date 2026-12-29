use crate::ui::kokonutui::shadow_text::{Light, ShadowText};
use incular::prelude::*;

pub fn preview() -> Widget {
    ShadowText::new("Sundial").into()
}

/// By the clock
///
/// The sun rises on the left at 6 in the morning and sets at 8 in the evening.
pub fn clock() -> Widget {
    ShadowText::new("Afternoon")
        .size(56.0)
        .light(Light::Clock)
        .into()
}
