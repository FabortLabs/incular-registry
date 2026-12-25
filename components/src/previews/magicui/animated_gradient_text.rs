use crate::ui::{magicui::animated_gradient_text::AnimatedGradientText, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    AnimatedGradientText::new("Introducing colour").into()
}

/// Aurora
///
/// With the colours of the northern lights.
pub fn aurora() -> Widget {
    AnimatedGradientText::new("Northern lights")
        .colors([
            hex(0xff_00_80),
            hex(0x79_28_ca),
            hex(0x00_70_f3),
            hex(0x38_bd_f8),
        ])
        .size(44.0)
        .into()
}
