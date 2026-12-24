use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    let terms = Signal::new(true);
    let news = Signal::new(false);
    Column::new([
        Checkbox::new("Accept the terms", terms),
        Checkbox::new("Send me news", news),
        Checkbox::new("Select all", Signal::new(false)).indeterminate(true),
        Checkbox::new("Not available", Signal::new(false)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
