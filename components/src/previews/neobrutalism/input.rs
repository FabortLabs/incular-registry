use crate::ui::neobrutalism::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    Input::new("Email", TextEditingController::new())
        .placeholder("you@example.com")
        .into()
}

/// Several lines
///
/// It grows with its text, up to six lines here.
pub fn lines() -> Widget {
    let text = TextEditingController::with_text("Dear neighbour,\nyour cat is on my roof again.");
    Input::new("Letter", text).lines(3, 6).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Input::new("Email", TextEditingController::new())
        .placeholder("Not now")
        .enabled(false)
        .into()
}
