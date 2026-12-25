use crate::ui::{
    button::{Button, ButtonVariant},
    stepper::{Step, Stepper},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Stepper::new(
        "Checkout",
        1,
        [
            Step::new("Address").description("Where to send it"),
            Step::new("Payment").description("Card or invoice"),
            Step::new("Review").description("Check and order"),
        ],
    )
    .into()
}

/// Titles only
pub fn titles() -> Widget {
    Stepper::new("Sign-up", 2, ["Account", "Profile", "Done"].map(Step::new)).into()
}

/// Controlled
///
/// Your app says which step it is at.
pub fn controlled() -> Widget {
    let at = Signal::new(0_usize);
    let next = at.clone();
    Column::new([
        Widget::from(Builder::new(move |_| {
            Stepper::new("Setup", at.get(), ["Plan", "Team", "Start"].map(Step::new)).into()
        })),
        Button::new("Next")
            .variant(ButtonVariant::Outline)
            .on_press(move || next.update(|at| *at = (*at + 1) % 4))
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
