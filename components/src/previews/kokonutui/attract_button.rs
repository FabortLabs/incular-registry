use crate::ui::{button::Button, kokonutui::attract_button::AttractButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    AttractButton::new(Button::new("Get closer")).into()
}
