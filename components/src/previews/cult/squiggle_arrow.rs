use crate::ui::cult::squiggle_arrow::{Squiggle, SquiggleArrow, Toward};
use incular::prelude::*;

pub fn preview() -> Widget {
    SquiggleArrow::new(Toward::Right).into()
}

/// Bouncy
pub fn bouncy() -> Widget {
    SquiggleArrow::new(Toward::Right)
        .squiggle(Squiggle::Bouncy)
        .into()
}

/// Smooth
pub fn smooth() -> Widget {
    SquiggleArrow::new(Toward::Right)
        .squiggle(Squiggle::Smooth)
        .into()
}

/// Directions
pub fn directions() -> Widget {
    Row::new([Toward::Left, Toward::Up, Toward::Down].map(SquiggleArrow::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(24.0)
        .into()
}
