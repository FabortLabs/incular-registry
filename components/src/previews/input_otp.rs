use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn preview() -> Widget {
    let code = TextEditingController::with_text("4071");
    InputOtp::new("Verification code", code, 6).into()
}

/// Four digits
pub fn four() -> Widget {
    InputOtp::new("PIN", TextEditingController::new(), 4).into()
}

/// Invalid
pub fn invalid() -> Widget {
    let code = TextEditingController::with_text("123456");
    InputOtp::new("Wrong code", code, 6).invalid(true).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let code = TextEditingController::with_text("40");
    InputOtp::new("Expired code", code, 6).enabled(false).into()
}
