use crate::ui::eldoraui::scale_letter_text::ScaleLetterText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScaleLetterText::new("Touch me").into()
}
