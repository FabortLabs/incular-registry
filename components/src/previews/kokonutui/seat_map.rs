use crate::ui::{
    kokonutui::seat_map::{SeatMap, Tier},
    theme::hex,
};
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(BTreeSet::from(["3C".to_owned()])),
        |selected, _| {
            let tiers = [
                Tier::new("More room", 2, 4800, hex(0x008b_5cf6)),
                Tier::new("Standard", 5, 1900, hex(0x0038_bdf8)),
            ];
            SeatMap::new("Seats", selected.clone(), [3, 3], tiers)
                .taken(["1A", "1F", "2C", "3A", "4D", "4E", "5B", "6F", "7A"])
                .into()
        },
    )
}
