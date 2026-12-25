use crate::ui::{
    button::Button,
    motionprimitives::glow_effect::{Glow, GlowEffect},
    theme::hex,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    example("Turning", Glow::Turn)
}

/// Pulse
pub fn pulse() -> Widget {
    example("Pulsing", Glow::Pulse)
}

/// Breathe
pub fn breathe() -> Widget {
    example("Breathing", Glow::Breathe)
}

/// Colours
pub fn colors() -> Widget {
    GlowEffect::new(Button::new("Two blues"))
        .colors([hex(0x0009_4cff), hex(0x0022_d3ee)])
        .blur(8.0)
        .into()
}

fn example(label: &str, glow: Glow) -> Widget {
    GlowEffect::new(Button::new(label))
        .glow(glow)
        .period(Duration::from_secs(3))
        .into()
}
