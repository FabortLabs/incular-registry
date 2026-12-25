use crate::ui::wigggle::{sky::Sky, weather::Weather};
use incular::prelude::*;

pub fn preview() -> Widget {
    Weather::new("Hamburg", Sky::PartlyCloudy, "18°").into()
}

/// Details
pub fn details() -> Widget {
    let details = [
        ("Wind", "12 km/h"),
        ("Feels like", "17°"),
        ("Rain", "10%"),
        ("Humidity", "62%"),
    ];
    Weather::new("Hamburg", Sky::PartlyCloudy, "18°")
        .details(details)
        .into()
}
