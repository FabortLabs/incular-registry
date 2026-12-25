use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn preview() -> Widget {
    let code = TextEditingController::with_text("4071");
    InputOtp::new("Verification code", code, 6).into()
}
