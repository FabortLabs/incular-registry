use crate::ui::motionprimitives::text_roll::TextRoll;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    TextRoll::new("Rolling along").into()
}

/// Slower
pub fn slower() -> Widget {
    TextRoll::new("Take it slow")
        .each(Duration::from_millis(180))
        .into()
}
