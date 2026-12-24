use crate::ui::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::new();
    let email = TextEditingController::with_text("not-an-address");
    Column::new([
        Input::new("Name", name).placeholder("Your name"),
        Input::new("Email", email).invalid(true),
        Input::new("Account", TextEditingController::new())
            .placeholder("Not available")
            .enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
