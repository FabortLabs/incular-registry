use crate::ui::eightbit::audio_settings::AudioSettings;
use incular::prelude::*;

pub fn preview() -> Widget {
    AudioSettings::new("Sound", Signal::new(false))
        .volume("Music", Signal::new(60.0))
        .volume("Effects", Signal::new(85.0))
        .volume("Voices", Signal::new(45.0))
        .into()
}
