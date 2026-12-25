use crate::ui::fancy::scramble_hover::ScrambleHover;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScrambleHover::new("Hover to encrypt").into()
}
