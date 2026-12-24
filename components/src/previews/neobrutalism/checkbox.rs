use crate::ui::neobrutalism::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Checkbox::new("Accept the terms", Signal::new(true)),
        Checkbox::new("Send me the newsletter", Signal::new(false)),
        Checkbox::new("Not available", Signal::new(false)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(8.0)
    .into()
}
