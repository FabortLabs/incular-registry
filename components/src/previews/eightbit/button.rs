use crate::ui::eightbit::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("START").into()
}

/// Secondary
pub fn secondary() -> Widget {
    Button::new("OPTIONS")
        .variant(ButtonVariant::Secondary)
        .into()
}

/// Outline
pub fn outline() -> Widget {
    Button::new("CREDITS")
        .variant(ButtonVariant::Outline)
        .into()
}

/// Destructive
pub fn destructive() -> Widget {
    Button::new("QUIT")
        .variant(ButtonVariant::Destructive)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Button::new("CONTINUE").enabled(false).into()
}
