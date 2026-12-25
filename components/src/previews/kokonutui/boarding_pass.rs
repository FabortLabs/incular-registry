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

/// On time
pub fn on_time() -> Widget {
    let pass = BoardingPass::new(
        "Northwind NW 311",
        Stop::new("VIE", "Vienna", "08:20"),
        Stop::new("OSL", "Oslo", "10:45"),
        "Mara Lindqvist",
    )
    .status(FlightStatus::OnTime)
    .detail("Gate", "F07")
    .detail("Seat", "4C");
    SizedBox::new().width(400.0).child(pass).into()
}
