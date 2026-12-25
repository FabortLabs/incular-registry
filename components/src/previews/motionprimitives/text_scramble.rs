use crate::ui::motionprimitives::text_scramble::TextScramble;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextScramble::new("Decoding the message").into()
}
