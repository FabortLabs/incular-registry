use crate::ui::eightbit::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Vibration", Signal::new(true)).into()
}

/// Off
pub fn off() -> Widget {
    Switch::new("Subtitles", Signal::new(false)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Switch::new("Online play", Signal::new(false))
        .enabled(false)
        .into()
}
