use crate::ui::{
    button::Button,
    field::Field,
    icon::{Glyph, icon},
    input::Input,
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::new();
    Input::new("Name", name).placeholder("Your name").into()
}

/// Label and description
///
/// `Field` adds both, and ties them to the input for screen readers.
pub fn field() -> Widget {
    let user = TextEditingController::new();
    Field::new("Username", move |field| field.input(user.clone()).into())
        .description("Letters and digits, at least three.")
        .into()
}

/// Password
pub fn password() -> Widget {
    let password = TextEditingController::with_text("correct horse");
    Input::new("Password", password).obscured(true).into()
}

/// With an icon
pub fn with_icon() -> Widget {
    let rating = TextEditingController::new();
    Builder::new(move |context| {
        let color = Theme::of(context).muted_foreground;
        Input::new("Favourites", rating.clone())
            .placeholder("Search your favourites")
            .leading(icon(Glyph::Star, 16.0, color))
            .into()
    })
    .into()
}

/// Invalid
pub fn invalid() -> Widget {
    let email = TextEditingController::with_text("not-an-address");
    Input::new("Email", email).invalid(true).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Input::new("Account", TextEditingController::new())
        .placeholder("Not available")
        .enabled(false)
        .into()
}

/// With a button
pub fn with_button() -> Widget {
    let words = TextEditingController::new();
    Row::new([
        Widget::from(Expanded::new(
            Input::new("Search", words).placeholder("Search the docs"),
        )),
        Button::new("Search").into(),
    ])
    .spacing(8.0)
    .into()
}
