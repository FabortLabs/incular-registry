use crate::ui::{
    theme::hex,
    timer::every,
    wigggle::now_playing::{NowPlaying, Skip},
};
use incular::prelude::*;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

/// The titles, how long they are, and the colours of their covers.
const SONGS: [(&str, Duration, u32); 3] = [
    ("Harbour lights", Duration::from_secs(212), 0x7c_5c_d6),
    ("Paper boats", Duration::from_secs(187), 0xd6_7c_5c),
    ("Low tide", Duration::from_secs(241), 0x3c_82_9a),
];

pub fn preview() -> Widget {
    let (song, position) = (Signal::new(0_usize), Signal::new(74 * SECOND));
    let playing = Signal::new(true);
    let go = {
        let (song, position) = (song.clone(), position.clone());
        move |songs: usize| {
            song.update(|song| *song = (*song + songs) % SONGS.len());
            position.set(Duration::ZERO);
        }
    };
    let (skip, now, running) = (go.clone(), position.clone(), playing.clone());
    let player = Builder::new(move |_| {
        let (title, length, color) = SONGS[song.get()];
        // The cover of the album goes here.
        let cover = Container::new().color(hex(color));
        let go = skip.clone();
        NowPlaying::new(
            title,
            "The Tidewaters",
            cover,
            playing.clone(),
            move |skip| {
                go(match skip {
                    Skip::Next => 1,
                    Skip::Previous => SONGS.len() - 1,
                });
            },
        )
        .time(now.get(), length)
        .into()
    });
    // Your player says where it is; here, a timer stands in for it.
    let tick = move || {
        position.update(|position| *position += SECOND);
        if position.get_untracked() > SECOND * 180 {
            go(1);
        }
    };
    every(SECOND, running, tick, player)
}
