use crate::ui::{
    avatar::Avatar,
    button::{Button, ButtonSize, ButtonVariant},
    item::Item,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Item::new("Ada Lovelace")
        .description("Invited you to a project")
        .media(Avatar::new("Ada Lovelace"))
        .actions(
            Button::new("Accept")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small),
        )
        .outlined(true)
        .into()
}

/// Without an outline
///
/// For lists that have a frame of their own.
pub fn plain() -> Widget {
    Item::new("Report.pdf").description("2.4 MB").into()
}

/// Pressable
///
/// The whole row is one button.
pub fn pressable() -> Widget {
    Item::new("Storage")
        .description("12 of 50 GB used")
        .outlined(true)
        .on_press(|| {})
        .into()
}

/// List
pub fn list() -> Widget {
    Column::new(
        ["Grace Hopper", "Alan Turing", "Katherine Johnson"]
            .map(|name| Item::new(name).media(Avatar::new(name)).outlined(true)),
    )
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
