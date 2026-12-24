use crate::ui::eightbit::{button::Button, card::Card};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("GAME OVER")
        .description("You found 3 of 12 secrets.")
        .footer(Button::new("TRY AGAIN"));
    SizedBox::new().width(320.0).child(card).into()
}
