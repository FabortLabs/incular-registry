use crate::ui::{
    theme::hex,
    uilayouts::image_reveal::{ImageReveal, RevealRow},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        Container::new().background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(180.0, 130.0),
            light,
        ))
    };
    ImageReveal::new(
        [
            RevealRow::new("Harbour", "Photos", picture(0x0e_74_90, 0x6e_e7_b7)),
            RevealRow::new("Night train", "Film", picture(0x31_2e_81, 0xf4_72_b6)),
            RevealRow::new("Salt flats", "Essay", picture(0xf9_73_17, 0xfd_e0_47)),
        ],
        |_| {},
    )
    .into()
}
