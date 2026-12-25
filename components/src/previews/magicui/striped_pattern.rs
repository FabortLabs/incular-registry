use crate::ui::magicui::striped_pattern::StripedPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    StripedPattern::new().into()
}

/// Wide stripes
///
/// Leaning the other way.
pub fn wide() -> Widget {
    StripedPattern::new()
        .spacing(32.0)
        .width(16.0)
        .angle(-30.0)
        .into()
}
