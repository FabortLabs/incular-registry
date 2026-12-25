use crate::ui::kokonutui::plucked_text::PluckedText;
use incular::prelude::*;

pub fn preview() -> Widget {
    PluckedText::new("Pluck the string").into()
}
