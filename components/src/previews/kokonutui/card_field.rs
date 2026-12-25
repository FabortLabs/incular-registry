use crate::ui::kokonutui::card_field::CardField;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(340.0)
        .child(CardField::new("Pay $24.00", |_| {}))
        .into()
}
