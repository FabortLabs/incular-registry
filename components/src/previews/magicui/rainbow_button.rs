use crate::ui::magicui::rainbow_button::RainbowButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    RainbowButton::new("Get unlimited access")
        .on_press(|| {})
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    RainbowButton::new("Sold out").enabled(false).into()
}
