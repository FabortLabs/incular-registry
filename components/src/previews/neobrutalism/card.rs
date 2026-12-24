use crate::ui::neobrutalism::{button::Button, card::Card};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Create a project")
        .description("Deploy it in one click.")
        .footer(Button::new("Deploy"));
    SizedBox::new().width(320.0).child(card).into()
}
