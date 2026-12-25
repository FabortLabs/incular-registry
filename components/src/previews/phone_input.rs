use crate::ui::phone_input::{COUNTRIES, PhoneInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let country = COUNTRIES.iter().find(|country| country.name == "United States");
    let number = TextEditingController::with_text("(555) 010-0123");
    PhoneInput::new("Phone number", Signal::new(country.copied()), number).into()
}
