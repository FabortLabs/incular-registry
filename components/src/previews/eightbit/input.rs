use crate::ui::eightbit::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    Input::new("Name", TextEditingController::new())
        .placeholder("Your name, hero")
        .into()
}

/// Several lines
pub fn lines() -> Widget {
    let text = TextEditingController::with_text("Day 12.\nThe barrel was empty.");
    Input::new("Diary", text).lines(3, 6).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Input::new("Name", TextEditingController::new())
        .placeholder("Locked")
        .enabled(false)
        .into()
}
