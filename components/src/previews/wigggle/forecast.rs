use crate::ui::wigggle::{
    forecast::{Day, Forecast},
    sky::Sky,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        Day::new("Mon", Sky::Clear, "24°", "14°"),
        Day::new("Tue", Sky::PartlyCloudy, "22°", "13°"),
        Day::new("Wed", Sky::Storm, "19°", "12°"),
        Day::new("Thu", Sky::Rain, "16°", "11°"),
        Day::new("Fri", Sky::Snow, "2°", "−4°"),
    ];
    Forecast::new("Hamburg", days).into()
}
