use crate::ui::cult::texture_button::{TextureButton, TextureVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        TextureButton::new("Save").on_press(|| {}),
        TextureButton::new("Upgrade")
            .variant(TextureVariant::Accent)
            .on_press(|| {}),
        TextureButton::new("Delete")
            .variant(TextureVariant::Destructive)
            .on_press(|| {}),
        TextureButton::new("Cancel")
            .variant(TextureVariant::Secondary)
            .on_press(|| {}),
    ])
    .spacing(12.0)
    .run_spacing(12.0)
    .into()
}
