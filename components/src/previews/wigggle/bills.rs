use crate::ui::wigggle::bills::{Bill, Bills};
use incular::prelude::*;

pub fn preview() -> Widget {
    Bills::new(
        "Bills this week",
        [
            Bill::new("Rent", "Paid on Monday", "€1,150"),
            Bill::new("Electricity", "Tomorrow", "€64"),
            Bill::new("Phone", "Friday 28", "€19"),
        ],
        Signal::new(vec![0]),
    )
    .into()
}
