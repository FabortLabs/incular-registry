use crate::ui::neobrutalism::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Loud mode", Signal::new(true)).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Switch::new("Quiet mode", Signal::new(false))
        .enabled(false)
        .into()
}
