use crate::ui::cult::gradient_heading::{GradientHeading, HeadingColor};
use incular::prelude::*;

pub fn preview() -> Widget {
    GradientHeading::new("Copy it. Own it.").into()
}

/// Colours
pub fn colors() -> Widget {
    let colors = [HeadingColor::Pink, HeadingColor::Blue, HeadingColor::Sunset];
    let words = ["Written in Rust", "Drawn natively", "Yours to change"];
    let lines = colors.into_iter().zip(words);
    let lines = lines.map(|(color, text)| GradientHeading::new(text).color(color).size(32.0));
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}

/// Size
pub fn size() -> Widget {
    let sizes = [24.0, 36.0, 52.0];
    let lines = sizes.map(|size| GradientHeading::new("Heading").size(size));
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}
