use crate::ui::field::Field;
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::with_text("Ada");
    let email = TextEditingController::with_text("ada@");
    Column::new([
        Field::new("Name", move |field| field.input(name.clone()).into())
            .description("Shown on your profile."),
        Field::new("Email", move |field| field.input(email.clone()).into())
            .error(Some("Enter a full email address.".into())),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
