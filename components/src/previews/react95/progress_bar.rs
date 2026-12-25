use crate::ui::react95::progress_bar::ProgressBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    ProgressBar::new("Copying", 0.45).into()
}

/// Tiles
pub fn tiles() -> Widget {
    ProgressBar::new("Installing", 0.7).tiles().into()
}
