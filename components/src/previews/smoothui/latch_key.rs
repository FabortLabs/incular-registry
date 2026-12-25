use crate::ui::{
    icons::lucide::{BELL, HOUSE},
    smoothui::latch_key::LatchKey,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let bell = LatchKey::new("Bell", Signal::new(true), |size, color| {
        vector(BELL, size, color)
    });
    let house = LatchKey::new("Lights", Signal::new(false), |size, color| {
        vector(HOUSE, size, color)
    });
    Wrap::new([bell, house]).spacing(24.0).into()
}
