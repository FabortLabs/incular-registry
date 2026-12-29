use crate::ui::{
    theme::hex,
    wigggle::playlist::{Playlist, Song},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let songs = [
        ("Harbour lights", "The Tidewaters", 0x7c_5c_d6),
        ("Paper boats", "The Tidewaters", 0xd6_7c_5c),
        ("Low tide", "Mara Lind", 0x3c_82_9a),
        ("Night ferry", "Oskar & Sons", 0x4d_7c_0f),
        ("Salt", "Mara Lind", 0xbe_12_3c),
    ];
    // The covers of the albums go here.
    let songs = songs
        .map(|(title, artist, color)| Song::new(title, artist, Container::new().color(hex(color))));
    Playlist::new(songs, Signal::new(0), Signal::new(false)).into()
}
