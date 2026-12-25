use crate::ui::react95::button::Button;
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("Cancel").into()
}

/// Primary
///
/// The one that Enter presses has a dark edge.
pub fn primary() -> Widget {
    Button::new("OK").primary().into()
}

/// Disabled
pub fn disabled() -> Widget {
    Button::new("Apply").enabled(false).into()
}
