use crate::ui::{
    icon::{Glyph, icon},
    item::Item,
    ncdai::swipe_actions::{SwipeAction, SwipeActions},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let row = |title: &str, text: &str| {
        let actions = [
            SwipeAction::new("Star", |color| icon(Glyph::Star, 16.0, color), || {}),
            SwipeAction::new("Delete", |color| icon(Glyph::Close, 16.0, color), || {})
                .destructive(),
        ];
        SwipeActions::new(76.0, Item::new(title).description(text), actions)
    };
    let rows = [
        row("Dinner on Friday?", "Drag this row to the left."),
        row(
            "Your train tickets",
            "Two seats, both by the window, leaving at noon.",
        )
        .open(),
    ];
    SizedBox::new()
        .width(360.0)
        .child(Column::new(rows).main_axis_size(MainAxisSize::Min))
        .into()
}
