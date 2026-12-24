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
            Button::icon("More", |color| icon(Glyph::ChevronDown, 16.0, color)),
        ],
    )
    .into()
}
