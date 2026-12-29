use crate::ui::assistantui::unfinished::Unfinished;
use incular::prelude::*;

/// A draft that was not sent
pub fn preview() -> Widget {
    let text = "Could you also check whether the lock opens on Sundays?";
    Unfinished::new("Not sent, from 14:20", text, "Restore", |_| {}).into()
}

/// An answer that was stopped
pub fn stopped() -> Widget {
    let text = "The lock opens on the hour, from eight in the morning until";
    Unfinished::new("You stopped this answer", text, "Continue", |_| {}).into()
}
