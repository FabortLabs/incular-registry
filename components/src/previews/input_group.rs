use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    input_group::{Addon, InputGroup},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let site = TextEditingController::with_text("example.com");
    InputGroup::new(Input::new("Website", site))
        .leading(Addon::text("https://"))
        .into()
}

/// Text after it
pub fn trailing() -> Widget {
    let price = TextEditingController::with_text("12.50");
    InputGroup::new(Input::new("Price in euros", price))
        .trailing(Addon::text("EUR"))
        .into()
}

/// Icon
pub fn with_icon() -> Widget {
    let folder = TextEditingController::with_text("projects");
    InputGroup::new(Input::new("Folder", folder))
        .leading(Addon::icon(|color| icon(Glyph::Folder, 16.0, color)))
        .into()
}

/// Button
pub fn button() -> Widget {
    let code = TextEditingController::with_text("SPRING");
    let clear = code.clone();
    InputGroup::new(Input::new("Discount code", code))
        .trailing(Addon::Button(
            Button::new("Clear")
                .variant(ButtonVariant::Ghost)
                .on_press(move || clear.clear()),
        ))
        .into()
}
