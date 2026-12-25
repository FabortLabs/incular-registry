use crate::ui::magicui::shiny_button::ShinyButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    ShinyButton::new("Shiny").on_press(|| {}).into()
}

/// Disabled
pub fn disabled() -> Widget {
    ShinyButton::new("Dull").enabled(false).into()
}
