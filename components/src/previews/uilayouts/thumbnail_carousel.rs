use crate::ui::{
    theme::hex,
    uilayouts::thumbnail_carousel::{Shot, ThumbnailCarousel},
};
use incular::prelude::*;

fn sample() -> ThumbnailCarousel {
    // Your pictures go here.
    let shot = |label: &str, from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        let light = LinearGradient::new(Offset::ZERO, Offset::new(300.0, 200.0), light);
        Shot::new(label, Container::new().background(light))
    };
    ThumbnailCarousel::new(
        "The house",
        Signal::new(0),
        [
            shot("The front", 0x0e_74_90, 0x6e_e7_b7),
            shot("The kitchen", 0xb4_53_09, 0xfd_e0_47),
            shot("The garden", 0x14_53_2d, 0xbe_f2_65),
            shot("The stairs", 0x31_2e_81, 0xf4_72_b6),
        ],
    )
    .height(200.0)
}

pub fn preview() -> Widget {
    sample().into()
}

/// Beside the picture
///
/// They scroll when there are more than fit.
pub fn beside() -> Widget {
    sample().beside().into()
}
