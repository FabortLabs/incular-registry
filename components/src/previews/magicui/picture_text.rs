use crate::ui::{
    magicui::{
        dither::{Dither, DitherPattern},
        picture_text::PictureText,
    },
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(480.0, 200.0),
        GradientStops::even(&[hex(0x06_b6_d4), hex(0x7c_3a_ed), hex(0xf9_73_15)]),
    );
    PictureText::new("OCEAN", Container::new().background(sky))
        .size(100.0)
        .into()
}

/// Moving
pub fn moving() -> Widget {
    let plasma = Dither::new(DitherPattern::Plasma)
        .dot(3.0)
        .color(hex(0xa8_55_f7));
    PictureText::new("LIVE", plasma).size(140.0).into()
}
