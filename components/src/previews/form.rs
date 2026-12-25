use crate::ui::{
    form::{Form, FormField},
    radio_group::{Radio, RadioGroup},
};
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

/// Any control
///
/// A field takes whatever control you build, and a check for it.
pub fn controls() -> Widget {
    let plan = Signal::new(None);
    let chosen = plan.clone();
    Form::new(
        "Plan",
        [FormField::new(
            "Plan",
            move |_| {
                RadioGroup::new(
                    "Plan",
                    plan.clone(),
                    [Radio::new("free", "Free"), Radio::new("team", "Team")],
                )
                .into()
            },
            move || chosen.get().is_none().then(|| "Choose a plan.".into()),
        )],
        || {},
    )
    .submit_label("Continue")
    .into()
}
