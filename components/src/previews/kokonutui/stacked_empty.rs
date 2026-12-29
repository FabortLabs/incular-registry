use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    kokonutui::stacked_empty::StackedEmpty,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    StackedEmpty::new(
        "No posts yet",
        "Write one and send it to all of your accounts.",
        |color| icon(Glyph::Plus, 16.0, color),
    )
    .action(Button::new("New post").size(ButtonSize::Small))
    .action(
        Button::new("Import")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small),
    )
    .into()
}
