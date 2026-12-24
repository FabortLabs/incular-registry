use crate::ui::{input::Input, input_mask::input_mask};
use incular::prelude::*;

pub fn preview() -> Widget {
    let expiry = TextEditingController::with_text("09/27");
    let card = TextEditingController::new();
    Column::new([
        input_mask(
            "#### #### #### ####",
            Input::new("Card number", card).placeholder("0000 0000 0000 0000"),
        ),
        input_mask("##/##", Input::new("Expiry date", expiry).placeholder("MM/YY")),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
