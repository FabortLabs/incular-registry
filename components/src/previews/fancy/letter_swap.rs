use crate::ui::fancy::letter_swap::LetterSwap;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        LetterSwap::new("Roll over me"),
        LetterSwap::new("There and back").ping_pong().downwards(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
