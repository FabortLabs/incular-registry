use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    tooltip::Tooltip,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Tooltip::new(
        "Saves to this computer",
        Button::new("Save").variant(ButtonVariant::Outline),
    )
    .into()
}

/// On an icon
///
/// It says in words what the icon means.
pub fn on_icon() -> Widget {
    Tooltip::new(
        "Add to favourites",
        Button::icon("Favourite", |color| icon(Glyph::Star, 16.0, color))
            .variant(ButtonVariant::Ghost),
    )
    .into()
}

/// Delay
pub fn delay() -> Widget {
    Tooltip::new(
        "That took a second",
        Button::new("Wait for it").variant(ButtonVariant::Outline),
    )
    .delay(Duration::from_secs(1))
    .into()
}
