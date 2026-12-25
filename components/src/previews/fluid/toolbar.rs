use crate::ui::{
    fluid::toolbar::{Tool, Toolbar},
    icons::lucide,
    vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let draw = |icon: Vector| move |color| vector(icon, 16.0, color);
    Toolbar::new(
        "Text",
        [
            Tool::switch("Bold", draw(lucide::BOLD), Signal::new(true)),
            Tool::switch("Italic", draw(lucide::ITALIC), Signal::new(false)),
            Tool::switch("Underline", draw(lucide::UNDERLINE), Signal::new(false)),
            Tool::new("Link", draw(lucide::LINK), || {}).apart(),
            Tool::new("List", draw(lucide::LIST_ORDERED), || {}),
            Tool::new("Undo", draw(lucide::UNDO_2), || {}).apart(),
            Tool::new("Redo", draw(lucide::REDO_2), || {}).enabled(false),
        ],
    )
    .into()
}
