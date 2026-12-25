use crate::ui::{input::Input, label::Label};
use incular::prelude::*;

pub fn preview() -> Widget {
    let email = TextEditingController::new();
    Column::new([
        Widget::from(Label::new("Email").required(true)),
        Input::new("Email", email)
            .placeholder("you@example.com")
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(8.0)
    .into()
}

/// Required
///
/// A star after the text. Screen readers say that it is required.
pub fn required() -> Widget {
    Label::new("Email").required(true).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Label::new("Not available").enabled(false).into()
}
