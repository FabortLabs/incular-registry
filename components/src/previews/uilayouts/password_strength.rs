use crate::ui::uilayouts::password_strength::PasswordStrength;
use incular::prelude::*;

pub fn preview() -> Widget {
    let password = TextEditingController::with_text("Winter7");
    SizedBox::new()
        .width(320.0)
        .child(PasswordStrength::new("New password", password))
        .into()
}
