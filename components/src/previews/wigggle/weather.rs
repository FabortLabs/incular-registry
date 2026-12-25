use crate::ui::wigggle::{sky::Sky, weather::Weather};
use incular::prelude::*;

pub fn preview() -> Widget {
    let details = [
        ("Wind", "12 km/h"),
        ("Feels like", "17°"),
        ("Rain", "10%"),
        ("Humidity", "62%"),
    ];
    Column::new([
        Weather::new("Hamburg", Sky::PartlyCloudy, "18°"),
        Weather::new("Hamburg", Sky::PartlyCloudy, "18°").details(details),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
