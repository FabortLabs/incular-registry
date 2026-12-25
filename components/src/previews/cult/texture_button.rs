use crate::ui::cult::texture_button::{TextureButton, TextureVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    TextureButton::new("Save").on_press(|| {}).into()
}

/// Accent
pub fn accent() -> Widget {
    TextureButton::new("Upgrade")
        .variant(TextureVariant::Accent)
        .on_press(|| {})
        .into()
}

/// Secondary
pub fn secondary() -> Widget {
    TextureButton::new("Cancel")
        .variant(TextureVariant::Secondary)
        .on_press(|| {})
        .into()
}

/// Destructive
pub fn destructive() -> Widget {
    TextureButton::new("Delete")
        .variant(TextureVariant::Destructive)
        .on_press(|| {})
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    TextureButton::new("Not yet").enabled(false).into()
}
