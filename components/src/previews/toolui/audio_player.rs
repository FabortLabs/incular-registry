use crate::ui::{timer, toolui::audio_player::AudioPlayer};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(42.0), Signal::new(false)),
        |(position, playing), _| {
            let dawn = LinearGradient::new(
                Offset::ZERO,
                Offset::new(56.0, 56.0),
                GradientStops::even(&[
                    Color::rgba(251, 191, 36, 255),
                    Color::rgba(219, 39, 119, 255),
                ]),
            );
            let player = AudioPlayer::new(
                "Why harbours sing",
                "Field notes, episode 12",
                Duration::from_mins(3),
                position.clone(),
                playing.clone(),
            )
            .picture(Container::new().background(dawn));
            // Your app plays the sound, and says how far it is.
            let (at, stop) = (position.clone(), playing.clone());
            let tick = move || {
                let next = (at.get_untracked() + 1.0).min(180.0);
                at.set(next);
                stop.set(next < 180.0);
            };
            timer::every(Duration::from_secs(1), playing.clone(), tick, player)
        },
    )
}
