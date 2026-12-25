use crate::ui::fancy::breathing_text::BreathingText;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    BreathingText::new("In and out").into()
}

/// All together
pub fn together() -> Widget {
    BreathingText::new("All at once")
        .delay(0.0)
        .period(Duration::from_secs(4))
        .into()
}
