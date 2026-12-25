use crate::ui::{
    magicui::hero_video::HeroVideo,
    theme::hex,
    video_player::{Playback, VideoPlayer},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

/// Your picture goes here.
fn poster() -> Widget {
    let sea = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 260.0),
        GradientStops::even(&[hex(0x0e_74_90), hex(0x67_e8_f9)]),
    );
    Container::new().background(sea).into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(0.0),
        duration: 95.0,
        volume: Signal::new(0.8),
    };
    let video = move || VideoPlayer::new("The sea", poster(), playback.clone()).into();
    SizedBox::new()
        .width(400.0)
        .child(HeroVideo::new("The sea", poster(), open, video))
        .into()
}
