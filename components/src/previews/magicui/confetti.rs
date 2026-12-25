use crate::ui::{
    button::Button,
    magicui::confetti::{Confetti, ConfettiSource},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Celebrate").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, button).into()
}

/// From the corners
pub fn corners() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Both sides").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, SizedBox::expand().child(Center::new(button)))
        .source(ConfettiSource::Corners)
        .into()
}

/// Rain
pub fn rain() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Let it rain").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, SizedBox::expand().child(Center::new(button)))
        .source(ConfettiSource::Rain)
        .count(160)
        .into()
}
