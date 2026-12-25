use crate::ui::video_player::{Playback, VideoPlayer};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your decoder draws this, for example into an external texture.
    let picture = Container::new().color(Color::rgba(38, 70, 83, 255));
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(75.0),
        duration: 596.0,
        volume: Signal::new(0.8),
    };
    VideoPlayer::new("Trailer", picture, playback).into()
}
