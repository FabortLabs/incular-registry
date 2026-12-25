use crate::ui::{elevenlabs::mic_selector::MicSelector, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let levels = Signal::new(vec![0.4; 24]);
    let selector = MicSelector::new(
        ["Desk microphone", "Headset", "Webcam"],
        Signal::new(0),
        Signal::new(false),
        levels.clone(),
    );
    // Your audio code sets the levels; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.1);
        let time = time.get_untracked();
        let level = |bar: u8| {
            let bar = f32::from(bar);
            let wave = bar.mul_add(0.9, time * 7.0).sin() * bar.mul_add(-0.4, time * 3.0).cos();
            wave.mul_add(0.4, 0.45)
        };
        levels.set((0..24).map(level).collect());
    };
    every(
        Duration::from_millis(100),
        Signal::new(true),
        listen,
        selector,
    )
}
