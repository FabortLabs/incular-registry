use crate::ui::magicui::morphing_text::MorphingText;
use incular::prelude::*;

pub fn preview() -> Widget {
    MorphingText::new(["Hello", "Morphing", "Text", "Again"]).into()
}
