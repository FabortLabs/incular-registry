use crate::ui::cult::squiggle_arrow::{Squiggle, SquiggleArrow, Toward};
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        SquiggleArrow::new(Toward::Right),
        SquiggleArrow::new(Toward::Down)
            .squiggle(Squiggle::Bouncy)
            .length(120.0),
        SquiggleArrow::new(Toward::Left).squiggle(Squiggle::Smooth),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
