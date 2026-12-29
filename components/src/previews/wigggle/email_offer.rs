use crate::ui::wigggle::email_offer::EmailOffer;
use incular::prelude::*;

pub fn preview() -> Widget {
    EmailOffer::new(
        "Before you go",
        "15 % off the next one",
        "Claim 15 %",
        |_| {},
    )
    .into()
}
