use crate::ui::elevenlabs::message::{Message, Sender};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Message::new(Sender::User, "You", "What is on my calendar today?"),
        Message::new(
            Sender::Assistant,
            "AI",
            "Two meetings: the design review at ten, and lunch with Grace at noon.",
        ),
        Message::new(Sender::User, "You", "Move lunch to one, please."),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}

/// Flat
///
/// For long answers: no bubble, only the text.
pub fn flat() -> Widget {
    Message::new(Sender::Assistant, "AI", "Lunch is at one now.")
        .flat()
        .into()
}
