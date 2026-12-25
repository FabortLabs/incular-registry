use crate::ui::textarea::Textarea;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bio = TextEditingController::with_text("I paint, mostly landscapes.");
    Textarea::new("About you", bio).into()
}

/// Limit
///
/// Nothing past it can be typed, and it says how much is left.
pub fn limit() -> Widget {
    let status = TextEditingController::with_text("Out for lunch");
    Textarea::new("Status", status).limit(80).into()
}

/// Height
///
/// It grows with the text, from the fewest lines to the most.
pub fn lines() -> Widget {
    let note = TextEditingController::new();
    Textarea::new("Note", note)
        .input(|input| input.placeholder("Write a note"))
        .lines(2, 6)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    let text = TextEditingController::with_text("This was sent.");
    Textarea::new("Message", text)
        .input(|input| input.enabled(false))
        .into()
}
