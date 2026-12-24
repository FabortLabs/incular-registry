use crate::ui::eightbit::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        Button::new("START"),
        Button::new("OPTIONS").variant(ButtonVariant::Secondary),
        Button::new("CREDITS").variant(ButtonVariant::Outline),
        Button::new("QUIT").variant(ButtonVariant::Destructive),
        Button::new("CONTINUE").enabled(false),
    ])
    .spacing(16.0)
    .run_spacing(16.0)
    .into()
}
