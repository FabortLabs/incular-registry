use crate::ui::ncdai::timescale::{Moment, Timescale};
use incular::prelude::*;

pub fn preview() -> Widget {
    let moments = [
        Moment::new("2019", "First sketch", "Drawn on the back of a ticket."),
        Moment::new(
            "2021",
            "First release",
            "Ten people used it, and wrote back.",
        ),
        Moment::new("2023", "A real office", "With a window and a plant."),
        Moment::new("2025", "Version 3", "Faster, smaller and calmer."),
    ];
    SizedBox::new()
        .width(440.0)
        .child(Timescale::new("History", moments))
        .into()
}
