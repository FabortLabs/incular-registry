use crate::ui::{
    button::{Button, ButtonVariant},
    motionprimitives::magnetic::Magnetic,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Magnetic::new(Button::new("Come closer")).into()
}

/// Strength
pub fn strength() -> Widget {
    let buttons = [("Weak", 0.15), ("Strong", 0.8)].map(|(label, strength)| {
        let button = Button::new(label).variant(ButtonVariant::Outline);
        Magnetic::new(button).strength(strength)
    });
    Row::new(buttons).main_axis_size(MainAxisSize::Min).into()
}
