use crate::ui::neobrutalism::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("New").into()
}

/// Neutral
pub fn neutral() -> Widget {
    Badge::new("Draft").neutral().into()
}
