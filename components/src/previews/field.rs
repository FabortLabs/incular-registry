use crate::ui::field::Field;
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::with_text("Ada");
    Field::new("Name", move |field| field.input(name.clone()).into())
        .description("Shown on your profile.")
        .into()
}

/// Error
///
/// It takes the place of the description, and screen readers say it.
pub fn error() -> Widget {
    let email = TextEditingController::with_text("ada@");
    Field::new("Email", move |field| field.input(email.clone()).into())
        .description("Only for sign-in.")
        .error(Some("Enter a full email address.".into()))
        .into()
}

/// Several
pub fn group() -> Widget {
    let city = TextEditingController::with_text("London");
    let postcode = TextEditingController::new();
    Column::new([
        Field::new("City", move |field| field.input(city.clone()).into()),
        Field::new("Postcode", move |field| {
            field.input(postcode.clone()).into()
        }),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
