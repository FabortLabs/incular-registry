use crate::ui::{
    ncdai::pocket_player::{PocketPlayer, PocketState, Track},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(PocketState::default, |state, _| {
        let song = |title: &str, artist: &str, seconds: u64| {
            Track::new(title, artist, Duration::from_secs(seconds))
        };
        let player = PocketPlayer::new(
            [
                song("Slow Ferry", "The Lanterns", 214),
                song("Paper Moon Motel", "Ada Quill", 187),
                song("Low Tide", "Ivo & Marsh", 243),
                song("Second Kettle", "The Lanterns", 158),
                song("Northern Line", "Ruth Oduya", 276),
                song("Moss", "Ivo & Marsh", 199),
                song("Goodnight, Harbour", "Ada Quill", 231),
            ],
            state.clone(),
        );
        // Your app plays the sound, and says how far it is.
        let position = state.position.clone();
        let tick = move || {
            position.update(|position| *position += Duration::from_secs(1));
        };
        timer::every(Duration::from_secs(1), state.playing.clone(), tick, player)
    })
}
