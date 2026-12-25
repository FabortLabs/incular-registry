use crate::ui::neobrutalism::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Accept the terms", Signal::new(true)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Checkbox::new("Not available", Signal::new(false))
        .enabled(false)
        .into()
}
