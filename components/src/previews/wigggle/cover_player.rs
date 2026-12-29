use crate::ui::{theme::hex, wigggle::cover_player::CoverPlayer};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    // The cover of the album goes here.
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(176.0, 176.0),
        GradientStops::even(&[hex(0x00f9_7316), hex(0x00db_2777), hex(0x004c_1d95)]),
    );
    let cover = Container::new().decoration(BoxDecoration::new().gradient(light));
    let playing = Signal::new(true);
    CoverPlayer::new("Harbour lights", "The Tidewaters", cover, playing, |_| {}).into()
}
