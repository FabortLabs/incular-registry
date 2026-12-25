use crate::ui::magicui::grid_pattern::GridPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    GridPattern::new()
        .lit([[1, 1], [3, 4], [5, 2], [7, 5], [9, 1], [10, 3]])
        .into()
}

/// Dashed
pub fn dashed() -> Widget {
    GridPattern::new().spacing(24.0).dashed(4.0, 3.0).into()
}

/// Blinking
///
/// Cells light up and go out, here and there.
pub fn blinking() -> Widget {
    GridPattern::new().spacing(28.0).blinking(24).into()
}

/// Under the pointer
///
/// The cell under the pointer is lit.
pub fn pointer() -> Widget {
    GridPattern::new().follows_pointer(true).into()
}
