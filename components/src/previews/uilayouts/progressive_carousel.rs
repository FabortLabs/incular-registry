use crate::ui::{
    theme::hex,
    uilayouts::progressive_carousel::{ProgressiveCarousel, ProgressiveSlide},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        Container::new().background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(400.0, 220.0),
            light,
        ))
    };
    ProgressiveCarousel::new(
        "Places",
        Signal::new(0),
        [
            ProgressiveSlide::new("Harbour", picture(0x0e_74_90, 0x6e_e7_b7)),
            ProgressiveSlide::new("Forest", picture(0x14_53_2d, 0xbe_f2_65)),
            ProgressiveSlide::new("Desert", picture(0xb4_53_09, 0xfd_e0_47)),
        ],
    )
    .height(220.0)
    .into()
}
