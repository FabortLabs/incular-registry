use crate::ui::rating::Rating;
use incular::prelude::*;

pub fn preview() -> Widget {
    Rating::new("Your rating", Signal::new(3)).into()
}

/// Read only
pub fn read_only() -> Widget {
    Rating::new("Average rating", Signal::new(4))
        .read_only(true)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Rating::new("Service", Signal::new(2)).enabled(false).into()
}
