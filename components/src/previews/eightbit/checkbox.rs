use crate::ui::eightbit::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Show hints", Signal::new(true)).into()
}

/// Not checked
pub fn unchecked() -> Widget {
    Checkbox::new("Hard mode", Signal::new(false)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Checkbox::new("Cloud saves", Signal::new(true))
        .enabled(false)
        .into()
}
