use crate::ui::wigggle::portfolio::Portfolio;
use incular::prelude::*;

pub fn preview() -> Widget {
    Portfolio::new(
        "Portfolio",
        "€24.8k",
        [
            ("Shares", 13_600.0),
            ("Bonds", 5_950.0),
            ("Gold", 3_220.0),
            ("Cash", 2_030.0),
        ],
    )
    .into()
}
