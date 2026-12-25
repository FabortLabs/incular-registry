use crate::ui::react95::{checkbox::Checkbox, group_box::GroupBox, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let sounds = Column::new([
        Checkbox::new("Play a sound at start", Signal::new(true)),
        Checkbox::new("Play a sound for errors", Signal::new(false)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(4.0);
    Window::new("Settings", GroupBox::new("Sounds", sounds)).into()
}
