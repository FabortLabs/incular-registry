use crate::ui::smoothui::caffeine_trace::{CaffeineTrace, Cup};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cups = Signal::new(vec![
        Cup::new("Espresso", 65.0, 7.5),
        Cup::new("Filter", 120.0, 11.0),
        Cup::new("Mate", 80.0, 16.0),
    ]);
    SizedBox::new()
        .width(420.0)
        .child(CaffeineTrace::new(cups))
        .into()
}
