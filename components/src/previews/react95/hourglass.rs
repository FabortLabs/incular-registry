use crate::ui::react95::{hourglass::Hourglass, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let row = Row::new([
        Widget::from(Hourglass::new("Copying")),
        Text::new("Copying files. This can take a while.").into(),
    ])
    .spacing(16.0);
    Window::new("Please wait", row).into()
}
