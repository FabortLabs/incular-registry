use crate::ui::stepper::{Step, Stepper};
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
