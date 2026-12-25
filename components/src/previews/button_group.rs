use crate::ui::{
    button::Button,
    button_group::ButtonGroup,
    icon::{Glyph, icon},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    ButtonGroup::new(
        "Message actions",
        [
            Button::new("Archive"),
            Button::new("Report"),
            Button::new("Snooze"),
        ],
    )
    .into()
}

/// With an icon
///
/// The action, and a button for more of them.
pub fn split() -> Widget {
    ButtonGroup::new(
        "Merge",
        [
            Button::new("Merge"),
            Button::icon("More ways to merge", |color| {
                icon(Glyph::ChevronDown, 16.0, color)
            }),
        ],
    )
    .into()
}

/// Icons only
pub fn icons() -> Widget {
    ButtonGroup::new(
        "Zoom",
        [
            Button::icon("Zoom out", |color| icon(Glyph::Minus, 16.0, color)),
            Button::icon("Zoom in", |color| icon(Glyph::Plus, 16.0, color)),
        ],
    )
    .into()
}
