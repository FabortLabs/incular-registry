use crate::ui::fancy::letter_swap::LetterSwap;
use incular::prelude::*;

pub fn preview() -> Widget {
    LetterSwap::new("Roll over me").into()
}

/// There and back
///
/// It returns when the pointer leaves.
pub fn ping_pong() -> Widget {
    LetterSwap::new("There and back").ping_pong().into()
}

/// Downwards
pub fn downwards() -> Widget {
    LetterSwap::new("From above").downwards().into()
}
