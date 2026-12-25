use crate::ui::{magicui::ripple_button::RippleButton, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    RippleButton::new("Press me").on_press(|| {}).into()
}

/// Colour
pub fn color() -> Widget {
    RippleButton::new("Press me")
        .color(hex(0x25_63_eb))
        .on_press(|| {})
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    RippleButton::new("Do not press").enabled(false).into()
}
