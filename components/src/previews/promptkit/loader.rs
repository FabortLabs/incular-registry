use crate::ui::promptkit::loader::{Loader, LoaderKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    let drawn = [
        LoaderKind::Classic,
        LoaderKind::Pulse,
        LoaderKind::Dots,
        LoaderKind::Typing,
        LoaderKind::Wave,
        LoaderKind::Bars,
        LoaderKind::Terminal,
    ];
    let drawn = Row::new(drawn.map(|kind| Loader::new(kind, "Loading").size(28.0)))
        .main_axis_size(MainAxisSize::Min)
        .spacing(28.0);
    Column::new([
        Widget::from(drawn),
        Loader::new(LoaderKind::Text, "Thinking").into(),
        Loader::new(LoaderKind::TextDots, "Searching").into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(28.0)
    .into()
}
