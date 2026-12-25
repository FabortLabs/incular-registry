use crate::ui::react95::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Show hidden files", Signal::new(true)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Checkbox::new("Not available", Signal::new(true))
        .enabled(false)
        .into()
}
