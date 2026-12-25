use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tools = [
        Tool::new("search_flights", ToolState::Completed, Signal::new(true))
            .input([("from", "Lisbon"), ("to", "Oslo")])
            .output("3 flights, the first at 07:10"),
        Tool::new("book_seat", ToolState::Processing, Signal::new(false)),
        Tool::new("send_mail", ToolState::Error, Signal::new(false))
            .output("The address is not known."),
    ];
    SizedBox::new()
        .width(400.0)
        .child(
            Column::new(tools)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0),
        )
        .into()
}
