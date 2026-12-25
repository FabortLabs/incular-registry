use crate::ui::react95::{checkbox::Checkbox, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = Column::new([
        Checkbox::new("Show hidden files", Signal::new(true)),
        Checkbox::new("Open each folder in its own window", Signal::new(false)),
        Checkbox::new("Not available", Signal::new(true)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(4.0);
    Window::new("Options", options).into()
}
