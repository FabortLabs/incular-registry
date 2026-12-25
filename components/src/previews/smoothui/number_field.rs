use crate::ui::{slider::Scale, smoothui::number_field::NumberField};
use incular::prelude::*;

pub fn preview() -> Widget {
    let guests = NumberField::new("Guests", Signal::new(2.0)).scale(Scale::new(1.0, 12.0, 1.0));
    SizedBox::new().width(180.0).child(guests).into()
}

/// Decimals
///
/// It writes as many as its step has.
pub fn decimals() -> Widget {
    let dose =
        NumberField::new("Dose in grams", Signal::new(7.5)).scale(Scale::new(0.0, 20.0, 0.25));
    SizedBox::new().width(180.0).child(dose).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let seats = NumberField::new("Seats", Signal::new(4.0)).enabled(false);
    SizedBox::new().width(180.0).child(seats).into()
}
