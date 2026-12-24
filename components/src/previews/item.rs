use crate::ui::{
    avatar::Avatar,
    button::{Button, ButtonSize, ButtonVariant},
    item::Item,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Item::new("Ada Lovelace")
            .description("Invited you to a project")
            .media(Avatar::new("Ada Lovelace"))
            .actions(
                Button::new("Accept")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small),
            )
            .outlined(true),
        Item::new("Storage")
            .description("12 of 50 GB used")
            .outlined(true)
            .on_press(|| {}),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
