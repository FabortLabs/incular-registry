use crate::ui::cult::family_button::FamilyButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    FamilyButton::new("Notes", || {
        Text::new("Buy milk, call the plumber, and water the plants.").into()
    })
    .into()
}
