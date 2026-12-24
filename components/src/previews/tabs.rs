use crate::ui::{
    card::Card,
    tabs::{Tab, Tabs},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = Signal::new("account");
    Tabs::new(
        "Settings",
        page,
        [
            Tab::new("account", "Account", || {
                Card::new()
                    .title("Account")
                    .description("Your name and email address.")
                    .into()
            }),
            Tab::new("password", "Password", || {
                Card::new()
                    .title("Password")
                    .description("Changing it signs out your other devices.")
                    .into()
            }),
            Tab::new("billing", "Billing", || SizedBox::shrink().into()).enabled(false),
        ],
    )
    .into()
}
