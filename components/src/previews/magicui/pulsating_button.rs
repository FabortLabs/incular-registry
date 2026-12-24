use crate::ui::magicui::pulsating_button::PulsatingButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    PulsatingButton::new("Join the beta").distance(12.0).into()
}
