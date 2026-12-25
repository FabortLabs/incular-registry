use crate::ui::smoothui::detent_dial::{DetentDial, Mode};
use incular::prelude::*;

pub fn preview() -> Widget {
    let modes = [
        Mode::new("Quick", "Answers at once, from memory."),
        Mode::new("Balanced", "Thinks a little before it answers."),
        Mode::new("Deep", "Takes its time and checks its work."),
    ];
    DetentDial::new("Answer mode", Signal::new(1), modes).into()
}
