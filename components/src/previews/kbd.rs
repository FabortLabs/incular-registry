use crate::ui::{
    button::{Button, ButtonVariant},
    kbd::Kbd,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Kbd::new(["Ctrl", "K"]).into()
}

/// One key
pub fn single() -> Widget {
    Kbd::new(["Esc"]).into()
}

/// In a button
pub fn in_button() -> Widget {
    Button::new("Search")
        .variant(ButtonVariant::Outline)
        .trailing(|_| Kbd::new(["/"]).into())
        .into()
}
