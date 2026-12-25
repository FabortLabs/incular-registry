use crate::ui::{button::Button, kokonutui::particle_button::ParticleButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0_u16),
        |bursts, _| {
            let count = bursts.clone();
            let button = Button::new("Save changes").on_press(move || {
                count.update(|count| *count = count.wrapping_add(1));
            });
            ParticleButton::new(button, bursts.clone()).into()
        },
    )
}
