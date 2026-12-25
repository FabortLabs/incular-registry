use crate::ui::{elevenlabs::orb::Orb, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let level = Signal::new(0.4);
    let orb = Orb::new("The assistant is speaking", level.clone());
    // Your audio code sets the level; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.05);
        let time = time.get_untracked();
        level.set((time * 9.0).sin().mul_add((time * 2.3).sin() * 0.4, 0.45));
    };
    let ball = SizedBox::new().width(180.0).height(180.0).child(orb);
    every(Duration::from_millis(50), Signal::new(true), listen, ball)
}
