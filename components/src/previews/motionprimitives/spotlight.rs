use crate::ui::{button::Button, card::Card, motionprimitives::spotlight::Spotlight};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Release notes")
        .description("Move the pointer over the card and the light follows.")
        .footer(Button::new("Read more"));
    SizedBox::new()
        .width(340.0)
        .child(Spotlight::new(card).radius(160.0))
        .into()
}
