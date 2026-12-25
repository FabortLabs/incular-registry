use crate::ui::kibo::relative_time::{RelativeTime, Zone};
use incular::prelude::*;

const HOUR: i32 = 3600;

fn zones() -> [Zone; 4] {
    [
        Zone::new("San Francisco", -8 * HOUR),
        Zone::new("London", 0),
        Zone::new("Mumbai", 5 * HOUR + HOUR / 2),
        Zone::new("Tokyo", 9 * HOUR),
    ]
}

pub fn preview() -> Widget {
    SizedBox::new()
        .width(320.0)
        .child(RelativeTime::new(zones()))
        .into()
}

/// One moment
///
/// When something happened or will happen, for everyone.
pub fn moment() -> Widget {
    let launch = 1_783_602_000;
    SizedBox::new()
        .width(320.0)
        .child(RelativeTime::new(zones()).at(launch))
        .into()
}
