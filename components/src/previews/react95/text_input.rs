use crate::ui::react95::text_input::TextInput;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextInput::new("Program", TextEditingController::new())
        .placeholder("The name of a program or folder")
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    TextInput::new("Path", TextEditingController::with_text("C:\\Games"))
        .enabled(false)
        .into()
}
