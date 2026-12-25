use crate::ui::{icons::lucide::BELL, reui::icon_stack::IconStack, vector::vector};
use incular::prelude::*;

pub fn preview() -> Widget {
    IconStack::new(|size, color| vector(BELL, size, color))
        .height(120.0)
        .into()
}
