use crate::ui::fancy::letter_weight::{LetterOrder, LetterWeight};
use incular::prelude::*;

pub fn preview() -> Widget {
    LetterWeight::new("Hover over me").into()
}

/// From the middle
pub fn middle() -> Widget {
    LetterWeight::new("Hover over me")
        .order(LetterOrder::Middle)
        .into()
}

/// Random
pub fn random() -> Widget {
    LetterWeight::new("Hover over me")
        .order(LetterOrder::Random)
        .into()
}
