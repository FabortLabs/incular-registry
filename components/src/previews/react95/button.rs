use crate::ui::react95::{button::Button, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let buttons = Wrap::new([
        Button::new("OK").primary(),
        Button::new("Cancel"),
        Button::new("Apply").enabled(false),
    ])
    .spacing(8.0);
    Window::new("Buttons", buttons).into()
}
