use crate::ui::{cult::merging_bubbles::MergingBubbles, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    MergingBubbles::new(220.0).into()
}

/// Colour
///
/// Small, beside a line of text.
pub fn color() -> Widget {
    MergingBubbles::new(64.0).color(hex(0x7c_3a_ed)).into()
}
