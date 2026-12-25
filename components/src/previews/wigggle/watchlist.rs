use crate::ui::wigggle::{stock::Stock, watchlist::Watchlist};
use incular::prelude::*;

pub fn preview() -> Widget {
    Watchlist::new(
        "Watchlist",
        [
            Stock::new(
                "KITE",
                "Kite & Sons",
                [96.2, 97.8, 97.1, 99.4, 101.3, 101.9, 104.4],
            ),
            Stock::new(
                "ANVL",
                "Anvil Works",
                [58.4, 58.9, 57.2, 57.5, 55.1, 55.0, 53.7],
            ),
            Stock::new(
                "MOSS",
                "Moss Gardens",
                [12.1, 12.0, 12.3, 12.2, 12.6, 12.5, 12.8],
            ),
        ],
    )
    .into()
}
