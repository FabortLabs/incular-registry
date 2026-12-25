use crate::ui::blocks::{
    account_page::{AccountPage, AccountStatus},
    code_form::CodeForm,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let form = CodeForm::new("Check your messages")
        .description("We sent a code with six digits to ada@example.com.")
        .on_submit(|_| {})
        .on_resend(30, || {});
    AccountPage::new(form).into()
}

/// Wrong code
///
/// The app checks the code and says how it went. Here only 123456 is right.
pub fn wrong() -> Widget {
    let status = Signal::new(AccountStatus::Failed("This is not the code.".into()));
    let set = status.clone();
    let form = CodeForm::new("Check your messages")
        .status(status)
        .on_submit(move |code| {
            set.set(if code == "123456" {
                AccountStatus::Ready
            } else {
                AccountStatus::Failed("This is not the code.".into())
            });
        });
    AccountPage::new(form).muted().into()
}
