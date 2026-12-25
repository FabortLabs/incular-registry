use crate::ui::{alert::Alert, kibo::qr_code::QrCode};
use incular::prelude::*;

pub fn preview() -> Widget {
    match QrCode::new("https://incular.dev") {
        Ok(code) => code.label("Link to Incular").into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}

/// Dots in colour
pub fn round() -> Widget {
    use crate::ui::theme::hex;
    match QrCode::new("https://incular.dev") {
        Ok(code) => code
            .round(true)
            .colors(hex(0x1e_3a_8a), hex(0xef_f6_ff))
            .into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}

/// With a mark
///
/// More of the code is there to correct errors, so it can still be read.
pub fn mark() -> Widget {
    use crate::ui::{icons::lucide, kibo::qr_code::Correction, vector::vector};
    match QrCode::with_correction("https://incular.dev", Correction::High) {
        Ok(code) => code
            .size(220.0)
            .middle(vector(lucide::ROCKET, 28.0, Color::BLACK))
            .into(),
        Err(error) => Alert::new(error.to_string()).into(),
    }
}
