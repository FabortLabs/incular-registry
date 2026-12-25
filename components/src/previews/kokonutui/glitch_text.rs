use crate::ui::kokonutui::glitch_text::GlitchText;
use incular::prelude::*;

pub fn preview() -> Widget {
    GlitchText::new("NO SIGNAL").into()
}

/// Stronger
pub fn stronger() -> Widget {
    GlitchText::new("STATIC").strength(2.0).into()
}
