use crate::ui::cult::{texture_button::TextureButton, texture_card::TextureCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let button = TextureButton::new("Join").on_press(|| {});
    let card = TextureCard::new("Early access")
        .description("Try new features before everyone else, and tell us what you think.")
        .child(Row::new([button]));
    SizedBox::new().width(320.0).child(card).into()
}
