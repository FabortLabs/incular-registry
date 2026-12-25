use crate::ui::magicui::text_flip::TextFlip;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextFlip::new("Point at me").into()
}
