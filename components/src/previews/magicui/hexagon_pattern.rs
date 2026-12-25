use crate::ui::magicui::hexagon_pattern::HexagonPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    HexagonPattern::new()
        .lit([[2, 1], [3, 3], [5, 2], [7, 4], [8, 1]])
        .into()
}

/// With gaps
pub fn gaps() -> Widget {
    HexagonPattern::new().radius(18.0).gap(6.0).into()
}
