use crate::ui::react95::{button::Button, text_input::TextInput, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let field = TextInput::new("Program", TextEditingController::new())
        .placeholder("The name of a program or folder");
    let row = Row::new([
        Widget::from(Expanded::new(field)),
        Button::new("Open").primary().into(),
    ])
    .spacing(8.0);
    Window::new("Run", row).into()
}
