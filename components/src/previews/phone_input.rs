use crate::ui::phone_input::{COUNTRIES, PhoneInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let country = COUNTRIES
        .iter()
        .find(|country| country.name == "United States");
    let number = TextEditingController::with_text("(555) 010-0123");
    PhoneInput::new("Phone number", Signal::new(country.copied()), number).into()
}

/// Some countries
///
/// `countries` limits the list to where you do business.
pub fn countries() -> Widget {
    let shown = COUNTRIES
        .iter()
        .filter(|country| ["Germany", "France"].contains(&country.name))
        .copied();
    PhoneInput::new("Phone", Signal::new(None), TextEditingController::new())
        .countries(shown)
        .into()
}

/// Invalid
pub fn invalid() -> Widget {
    let country = COUNTRIES.iter().find(|country| country.name == "Germany");
    let number = TextEditingController::with_text("12");
    PhoneInput::new("Mobile", Signal::new(country.copied()), number)
        .invalid(true)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    let number = TextEditingController::new();
    PhoneInput::new("Fax", Signal::new(None), number)
        .enabled(false)
        .into()
}
