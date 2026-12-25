use crate::ui::wigggle::spending::Spending;
use incular::prelude::*;

pub fn preview() -> Widget {
    Spending::new(
        "Spent in March",
        "€2,140",
        [
            ("Rent", 1_150.0),
            ("Food", 420.0),
            ("Travel", 260.0),
            ("Fun", 190.0),
            ("Gifts", 120.0),
        ],
    )
    .into()
}
