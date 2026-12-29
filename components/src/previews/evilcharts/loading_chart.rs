use crate::ui::evilcharts::loading_chart::{LoadingChart, LoadingMarks};
use incular::prelude::*;

pub fn preview() -> Widget {
    LoadingChart::new(LoadingMarks::Bars).into()
}

/// Line
pub fn line() -> Widget {
    LoadingChart::new(LoadingMarks::Line)
        .text("Fetching prices")
        .into()
}

/// Ring
pub fn ring() -> Widget {
    LoadingChart::new(LoadingMarks::Ring).into()
}
