use crate::ui::neobrutalism::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        Button::new("Main"),
        Button::new("Neutral").variant(ButtonVariant::Neutral),
        Button::new("Reverse").variant(ButtonVariant::Reverse),
        Button::new("Flat").variant(ButtonVariant::Flat),
        Button::new("Disabled").enabled(false),
    ])
    .spacing(16.0)
    .run_spacing(16.0)
    .into()
}
