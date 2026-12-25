use crate::ui::{theme::hex, wigggle::now_playing::NowPlaying};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    // The cover of the album goes here.
    let cover = Container::new().color(hex(0x7c_5c_d6));
    let playing = Signal::new(true);
    NowPlaying::new("Harbour lights", "The Tidewaters", cover, playing, |_skip| {})
        .time(Duration::from_secs(74), Duration::from_secs(212))
        .into()
}
