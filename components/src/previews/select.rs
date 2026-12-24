use crate::ui::select::{Select, SelectOption};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fruit = Signal::new(Some("banana"));
    Container::new()
        .width(200.0)
        .child(
            Select::new(
                "Fruit",
                fruit,
                [
                    SelectOption::new("apple", "Apple"),
                    SelectOption::new("banana", "Banana"),
                    SelectOption::new("cherry", "Cherry").enabled(false),
                    SelectOption::new("mango", "Mango"),
                ],
            )
            .placeholder("Pick a fruit"),
        )
        .into()
}
