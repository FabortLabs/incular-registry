use crate::ui::wigggle::{
    time::Time,
    world_clocks::{Place, WorldClocks},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let now = 10 * 3600 + 24 * 60;
    let place = |name, hours: i64, difference| {
        Place::new(name, Time::from_seconds(now + hours * 3600), difference)
    };
    WorldClocks::new(
        "World",
        [
            place("Tokyo", 8, "+8 h"),
            place("Nairobi", 2, "+2 h"),
            place("Lima", -6, "−6 h"),
        ],
    )
    .into()
}
