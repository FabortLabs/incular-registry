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

/// Nothing chosen
pub fn placeholder() -> Widget {
    let theme = Signal::new(None);
    let select = Select::new(
        "Appearance",
        theme,
        [
            SelectOption::new("light", "Light"),
            SelectOption::new("dark", "Dark"),
            SelectOption::new("system", "System"),
        ],
    )
    .placeholder("Choose one");
    SizedBox::new().width(200.0).child(select).into()
}

/// Many options
///
/// The list scrolls, and typing jumps to an option.
pub fn many() -> Widget {
    let hours = (0..24_u8).map(|hour| SelectOption::new(hour, format!("{hour:02}:00")));
    let select = Select::new("Start", Signal::new(Some(9)), hours);
    SizedBox::new().width(200.0).child(select).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let select = Select::new(
        "Currency",
        Signal::new(Some("eur")),
        [SelectOption::new("eur", "Euro")],
    )
    .enabled(false);
    SizedBox::new().width(200.0).child(select).into()
}
