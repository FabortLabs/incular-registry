use crate::ui::{
    drawing::scatter,
    elevenlabs::{
        audio_player::{Playback, Track},
        speaker::{Record, Speaker},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const SONGS: [(&str, &str, u64); 3] = [
    ("Morning on the harbor", "Northside Trio", 184),
    ("Paper lanterns", "Ines Okafor", 211),
    ("Slow train north", "The Quiet Hours", 156),
];

/// Made up loudnesses that swell and fade as music does.
fn levels(song: u16) -> impl Iterator<Item = f32> {
    (0_u16..240).map(move |at| {
        let place = f32::from(at) * 0.11;
        let swell = (place + f32::from(song)).sin().mul_add(0.3, 0.6);
        swell * scatter(at.wrapping_add(song * 300)).mul_add(0.6, 0.4)
    })
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let playback = Playback {
                position: Signal::new(38.0),
                ..Playback::default()
            };
            (
                playback,
                Signal::new(0.7),
                Signal::new(0.2_f32),
                Signal::new(0_u16),
            )
        },
        |(playback, volume, level, tick), _| {
            let records = SONGS.iter().zip(0_u16..);
            let records = records.map(|((title, artist, seconds), song)| {
                let track = Track::new(*title, Duration::from_secs(*seconds));
                Record::new(track, *artist, levels(song))
            });
            let speaker = Speaker::new(records, playback.clone(), volume.clone(), level.clone());
            let (own, volume) = (playback.clone(), volume.clone());
            let (level, tick) = (level.clone(), tick.clone());
            let play = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                let loud = if volume.get_untracked() > 0.0 {
                    1.0
                } else {
                    0.0
                };
                level.set(scatter(now) * loud);
                if let Some((_, _, seconds)) = SONGS.get(own.track.get_untracked()) {
                    own.advance(Duration::from_millis(100), Duration::from_secs(*seconds));
                }
            };
            let period = Duration::from_millis(100);
            let speaker = every(period, playback.playing.clone(), play, speaker);
            SizedBox::new().width(420.0).child(speaker).into()
        },
    )
}
