use crate::ui::assistantui::refusal::Refusal;
use incular::prelude::*;

pub fn preview() -> Widget {
    Refusal::new(
        "I can't look up who owns that boat",
        "It would tell you where a private person lives.",
        "Privacy",
        ["Write to the harbour office", "Leave a note"],
        |_| {},
    )
    .into()
}
