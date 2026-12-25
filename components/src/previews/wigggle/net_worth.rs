use crate::ui::wigggle::net_worth::NetWorth;
use incular::prelude::*;

pub fn preview() -> Widget {
    NetWorth::new(
        "Savings",
        [
            ("January", 8_200.0),
            ("February", 8_650.0),
            ("March", 8_400.0),
            ("April", 9_100.0),
            ("May", 9_900.0),
            ("June", 9_600.0),
            ("July", 10_400.0),
            ("August", 11_250.0),
        ],
        |value| format!("€{value:.0}"),
    )
    .into()
}
