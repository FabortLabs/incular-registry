use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    Loader::new(LoaderKind::Classic, "Loading")
        .size(28.0)
        .into()
}

/// Pulse
pub fn pulse() -> Widget {
    Loader::new(LoaderKind::Pulse, "Loading").size(28.0).into()
}

/// Dots
pub fn dots() -> Widget {
    Loader::new(LoaderKind::Dots, "Loading").size(28.0).into()
}

/// Typing
pub fn typing() -> Widget {
    Loader::new(LoaderKind::Typing, "Loading").size(28.0).into()
}

/// Wave
pub fn wave() -> Widget {
    Loader::new(LoaderKind::Wave, "Loading").size(28.0).into()
}

/// Bars
pub fn bars() -> Widget {
    Loader::new(LoaderKind::Bars, "Loading").size(28.0).into()
}

/// Terminal
pub fn terminal() -> Widget {
    Loader::new(LoaderKind::Terminal, "Loading")
        .size(28.0)
        .into()
}

/// Text
pub fn text() -> Widget {
    Loader::new(LoaderKind::Text, "Thinking").into()
}

/// Text with dots
pub fn text_dots() -> Widget {
    Loader::new(LoaderKind::TextDots, "Searching").into()
}
