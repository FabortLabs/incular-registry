use crate::ui::magicui::word_rotate::WordRotate;
use incular::prelude::*;

pub fn preview() -> Widget {
    WordRotate::new(["Fast", "Native", "Yours"]).into()
}
