use crate::ui::kokonutui::todo::{Todo, TodoItem, TodoState};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        TodoItem::new("Find three flats near the station", TodoState::Completed),
        TodoItem::new("Compare the rents", TodoState::InProgress).doing("Comparing the rents"),
        TodoItem::new("Book a visit", TodoState::Pending),
        TodoItem::new("Write to the agent", TodoState::Pending),
    ];
    SizedBox::new()
        .width(340.0)
        .child(Todo::new("Plan", items))
        .into()
}
