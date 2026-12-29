use crate::ui::{
    elevenlabs::audio_player::{AudioPlayer, Playback, Track},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(tracks: &[(&'static str, u64)]) -> Widget {
    let tracks: Vec<_> = tracks
        .iter()
        .map(|(title, seconds)| Track::new(*title, Duration::from_secs(*seconds)))
        .collect();
    Widget::with_mounted_value(Playback::default, move |playback, _| {
        let player = AudioPlayer::new(tracks.clone(), playback.clone());
        let (own, tracks) = (playback.clone(), tracks.clone());
        let tick = Duration::from_millis(250);
        let play = move || {
            if let Some(track) = tracks.get(own.track.get_untracked()) {
                own.advance(tick, track.length);
            }
        };
        let player = every(tick, playback.playing.clone(), play, player);
        SizedBox::new().width(440.0).child(player).into()
    })
}

pub fn preview() -> Widget {
    example(&[
        ("Morning on the harbor", 184),
        ("Paper lanterns", 211),
        ("Slow train north", 156),
        ("The last warm evening", 242),
    ])
}

/// One track
pub fn one() -> Widget {
    example(&[("Voice message from Maya", 47)])
}
