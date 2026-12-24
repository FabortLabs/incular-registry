use crate::ui::elevenlabs::voice_button::{VoiceButton, VoiceState};
use incular::prelude::*;

pub fn preview() -> Widget {
    let levels = [0.2, 0.5, 0.9, 0.6, 0.3, 0.7, 1.0, 0.5, 0.8, 0.4, 0.6, 0.2];
    Wrap::new([
        VoiceButton::new("Dictate", VoiceState::Idle).shortcut("Ctrl+Space"),
        VoiceButton::new("Listening", VoiceState::Recording).levels(levels),
        VoiceButton::new("One moment", VoiceState::Processing),
        VoiceButton::new("Sent", VoiceState::Success),
        VoiceButton::new("Try again", VoiceState::Error),
    ])
    .spacing(12.0)
    .run_spacing(12.0)
    .into()
}
