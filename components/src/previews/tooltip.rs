use crate::ui::{
    button::{Button, ButtonVariant},
    tooltip::Tooltip,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Tooltip::new(
        "Saves to this computer",
        Button::new("Save").variant(ButtonVariant::Outline),
    )
    .into()
}
