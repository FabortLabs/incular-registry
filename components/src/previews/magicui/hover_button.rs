use crate::ui::magicui::hover_button::HoverButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoverButton::new("Point at me").on_press(|| {}).into()
}

/// Disabled
pub fn disabled() -> Widget {
    HoverButton::new("Not now").enabled(false).into()
}
