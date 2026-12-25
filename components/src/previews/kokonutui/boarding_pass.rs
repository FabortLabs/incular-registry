use crate::ui::kokonutui::boarding_pass::{BoardingPass, FlightStatus, Stop};
use incular::prelude::*;

pub fn preview() -> Widget {
    let pass = BoardingPass::new(
        "Northwind NW 482",
        Stop::new("LIS", "Lisbon", "14:35"),
        Stop::new("VIE", "Vienna", "19:10"),
        "Mara Lindqvist",
    )
    .status(FlightStatus::Delayed)
    .changed("Gate", "B12", "C4")
    .detail("Boards", "14:05")
    .detail("Seat", "18A")
    .note("Friday 12 June. Doors close 15 minutes before departure.");
    SizedBox::new().width(400.0).child(pass).into()
}
