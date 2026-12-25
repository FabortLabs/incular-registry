use crate::ui::{fancy::media_between_text::MediaBetweenText, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 56.0),
            GradientStops::even(&[hex(0x001d_4ed8), hex(0x00fd_ba74)]),
        ))
        .child(SizedBox::expand());
    MediaBetweenText::new("Evening", sky, "skies").into()
}
