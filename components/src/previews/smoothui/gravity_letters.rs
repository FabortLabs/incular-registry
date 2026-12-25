use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::gravity_letters::GravityLetters,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |fallen, _| {
            let toggle = fallen.clone();
            let label = if fallen.get() { "Stand up" } else { "Let go" };
            let button = Button::new(label)
                .variant(ButtonVariant::Outline)
                .on_press(move || toggle.update(|fallen| *fallen = !*fallen));
            let letters = GravityLetters::new("Gravity", fallen.clone());
            Column::new([letters.into(), Widget::from(button)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
