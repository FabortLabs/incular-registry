use crate::ui::{
    elevenlabs::message::{Message, Sender},
    promptkit::chat_container::ChatContainer,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let messages = [
        Message::new(Sender::User, "You", "Which lakes are good for a swim?"),
        Message::new(
            Sender::Assistant,
            "Ada",
            "The two in the hills are clean and warm until late September.",
        ),
        Message::new(Sender::User, "You", "Can I get there by bus?"),
        Message::new(Sender::Assistant, "Ada", "Yes, line 12 stops at both."),
    ];
    SizedBox::new()
        .width(420.0)
        .height(280.0)
        .child(ChatContainer::new("Chat with Ada", messages))
        .into()
}
