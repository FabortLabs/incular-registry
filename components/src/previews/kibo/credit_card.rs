use crate::ui::kibo::credit_card::{CreditCard, Details};
use incular::prelude::*;

pub fn preview() -> Widget {
    CreditCard::new(Details {
        issuer: "Example Bank".into(),
        number: "•••• •••• •••• 4242".into(),
        holder: "Ada Lovelace".into(),
        expiry: "12/30".into(),
        code: "123".into(),
    })
    .into()
}
