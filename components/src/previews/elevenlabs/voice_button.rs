use crate::ui::{
    countdown::pause,
    elevenlabs::voice_button::{VoiceButton, VoiceState},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let state = Signal::new(VoiceState::Idle);
    Builder::new(move |_| {
        let (label, next, wait) = match state.get() {
            VoiceState::Idle | VoiceState::Error => ("Dictate", VoiceState::Recording, None),
            VoiceState::Recording => ("Listening", VoiceState::Processing, None),
            VoiceState::Processing => ("One moment", VoiceState::Success, Some(1500)),
            VoiceState::Success => ("Sent", VoiceState::Idle, Some(1500)),
        };
        let (pressed, ended) = (state.clone(), state.clone());
        let button = VoiceButton::new(label, state.get())
            .shortcut("Ctrl+Space")
            .levels([0.2, 0.5, 0.9, 0.6, 0.3, 0.7, 1.0, 0.5, 0.8, 0.4, 0.6, 0.2])
            .on_press(move || {
                pressed.set(next);
            });
        // Your app writes the text down; here, a pause stands in for it.
        wait.map_or_else(
            || button.clone().into(),
            |wait| {
                pause(Duration::from_millis(wait), button.clone(), move || {
                    ended.set(next);
                })
            },
        )
    })
    .into()
}

/// Recording
///
/// `levels` are how loud it was, from the microphone.
pub fn recording() -> Widget {
    let time = Signal::new(0.0_f32);
    let heard = time.clone();
    let button = Builder::new(move |_| {
        let time = time.get();
        let levels = (0_u8..12).map(|index| {
            let wave = f32::from(index).mul_add(0.9, time * 6.0);
            (wave.sin() * (wave * 0.37).cos()).abs().mul_add(0.8, 0.2)
        });
        VoiceButton::new("Listening", VoiceState::Recording)
            .levels(levels)
            .into()
    });
    let listen = move || heard.update(|time| *time += 0.08);
    every(Duration::from_millis(80), Signal::new(true), listen, button)
}

/// Processing
pub fn processing() -> Widget {
    VoiceButton::new("One moment", VoiceState::Processing).into()
}

/// Success
pub fn success() -> Widget {
    VoiceButton::new("Sent", VoiceState::Success).into()
}

/// Error
pub fn error() -> Widget {
    VoiceButton::new("Try again", VoiceState::Error).into()
}
