use crate::ui::{theme::hex, uilayouts::photo_card::PhotoCard};
use incular::prelude::*;

// Your photo goes here.
fn photo(from: u32, to: u32) -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 240.0),
        GradientStops::even(&[hex(from), hex(to)]),
    );
    Container::new().background(light).into()
}

pub fn preview() -> Widget {
    PhotoCard::new("Lighthouse", "Visit", photo(0x0e_74_90, 0xfd_e6_8a), || {}).into()
}

/// With a text
///
/// It covers the photo while the card is pointed at.
pub fn about() -> Widget {
    PhotoCard::new("Ines Marsh", "Meet", photo(0x7f_1d_1d, 0xfb_92_3c), || {})
        .about(
            "Keeps the lamp burning since 1998, and knows every ship by its horn.",
            Color::rgba(154, 52, 18, 255),
        )
        .into()
}
