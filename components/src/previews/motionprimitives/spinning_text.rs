use crate::ui::motionprimitives::spinning_text::SpinningText;
use incular::prelude::*;

pub fn preview() -> Widget {
    SpinningText::new("made by hand • built to last • ")
        .radius(70.0)
        .size(18.0)
        .into()
}

/// Reverse
pub fn reverse() -> Widget {
    SpinningText::new("the other way around • ")
        .radius(60.0)
        .reverse(true)
        .into()
}
