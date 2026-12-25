use crate::ui::magicui::dot_pattern::DotPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    DotPattern::new().radius(1.5).glow(true).into()
}

/// Plain
///
/// Without the glow.
pub fn plain() -> Widget {
    DotPattern::new().spacing(24.0).into()
}
