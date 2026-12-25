use crate::ui::eightbit::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("LVL 42").into()
}

/// Colours
pub fn colors() -> Widget {
    Badge::new("BOSS")
        .colors(Color::rgba(185, 28, 28, 255), Color::WHITE)
        .into()
}
