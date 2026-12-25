use crate::ui::{magicui::line_shadow_text::LineShadowText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    LineShadowText::new("Ship fast").size(64.0).into()
}

/// Colour
pub fn color() -> Widget {
    LineShadowText::new("Slow down")
        .shadow(hex(0xef_44_44))
        .into()
}
