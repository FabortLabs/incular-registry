use crate::ui::promptkit::tool::{Tool, ToolState};
use incular::prelude::*;

pub fn preview() -> Widget {
    Tool::new("search_flights", ToolState::Completed, Signal::new(true))
        .input([("from", "Lisbon"), ("to", "Oslo")])
        .output("3 flights, the first at 07:10")
        .into()
}

/// Processing
pub fn processing() -> Widget {
    Tool::new("book_seat", ToolState::Processing, Signal::new(false)).into()
}

/// Ready
pub fn ready() -> Widget {
    Tool::new("send_mail", ToolState::Ready, Signal::new(false))
        .input([("to", "ada@example.com")])
        .into()
}

/// Error
pub fn error() -> Widget {
    Tool::new("send_mail", ToolState::Error, Signal::new(true))
        .output("The address is not known.")
        .into()
}
