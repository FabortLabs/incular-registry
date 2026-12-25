use crate::ui::{input::Input, input_mask::input_mask};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = TextEditingController::with_text("4000 1234");
    input_mask(
        "#### #### #### ####",
        Input::new("Card number", card).placeholder("0000 0000 0000 0000"),
    )
    .into()
}

/// Date
pub fn date() -> Widget {
    let expiry = TextEditingController::with_text("09/27");
    input_mask(
        "##/##",
        Input::new("Expiry date", expiry).placeholder("MM/YY"),
    )
    .into()
}

/// Phone number
pub fn phone() -> Widget {
    let phone = TextEditingController::new();
    input_mask(
        "(###) ###-####",
        Input::new("Phone", phone).placeholder("(555) 010-0123"),
    )
    .into()
}
