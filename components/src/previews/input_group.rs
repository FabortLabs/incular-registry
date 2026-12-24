use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input,
    input_group::{Addon, InputGroup},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let site = TextEditingController::with_text("example.com");
    let price = TextEditingController::with_text("12.50");
    let clear = site.clone();
    Column::new([
        InputGroup::new(Input::new("Website", site))
            .leading(Addon::text("https://"))
            .trailing(Addon::Button(
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || clear.clear()),
            )),
        InputGroup::new(Input::new("Price in euros", price)).trailing(Addon::text("EUR")),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
