use crate::ui::{
    badge::Badge,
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

/// Disabled
///
/// The arrow keys pass over it.
pub fn disabled() -> Widget {
    let panel = |text: &'static str| move || Badge::new(text).into();
    Tabs::new(
        "Reports",
        Signal::new(1),
        [
            Tab::new(1, "This week", panel("Seven days")),
            Tab::new(2, "This year", panel("Twelve months")),
            Tab::new(3, "Compare", panel("")).enabled(false),
        ],
    )
    .into()
}
