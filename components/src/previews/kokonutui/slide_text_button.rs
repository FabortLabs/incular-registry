use crate::ui::kokonutui::slide_text_button::SlideTextButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    SlideTextButton::new("Browse components", "There are hundreds", || {}).into()
}

/// Outlined
pub fn outlined() -> Widget {
    SlideTextButton::new("Read the docs", "Read the docs", || {})
        .outlined()
        .into()
}
