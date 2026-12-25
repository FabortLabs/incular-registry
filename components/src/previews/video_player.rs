use crate::ui::{
    timer::every,
    video_player::{Playback, VideoPlayer},
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    // Your decoder draws this, for example into an external texture.
    let picture = Container::new().color(Color::rgba(38, 70, 83, 255));
    let length = 596.0;
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(75.0),
        duration: length,
        volume: Signal::new(0.8),
    };
    let (playing, position) = (playback.playing.clone(), playback.position.clone());
    let player = VideoPlayer::new("Trailer", picture, playback);
    // It says where it is, too; here, a timer stands in for it.
    let step = Duration::from_millis(250);
    let tick =
        move || position.update(|position| *position = length.min(*position + step.as_secs_f64()));
    every(step, playing, tick, player)
}
