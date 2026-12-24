use crate::ui::diceui::timeline::{Event, Timeline};
use incular::prelude::*;

pub fn preview() -> Widget {
    Timeline::new([
        Event::new("Ordered", "Monday", "We have your order."),
        Event::new("Shipped", "Tuesday", "It left the warehouse."),
        Event::new("Delivered", "Thursday", "Not there yet."),
    ])
    .active(1)
    .into()
}
