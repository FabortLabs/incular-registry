use crate::ui::form::{Form, FormField};
use incular::prelude::*;

pub fn preview() -> Widget {
    let (name, email) = (TextEditingController::new(), TextEditingController::new());
    let sent = name.clone();
    Form::new(
        "Sign up",
        [
            FormField::text("Name", name, |name| {
                name.trim().is_empty().then(|| "Enter your name.".into())
            }),
            FormField::text("Email", email, |email| {
                (!email.contains('@')).then(|| "Enter an email address.".into())
            })
            .description("We only write about your account."),
        ],
        move || sent.clear(),
    )
    .submit_label("Create account")
    .into()
}
