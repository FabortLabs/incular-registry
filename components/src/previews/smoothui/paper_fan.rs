use crate::ui::{smoothui::paper_fan::PaperFan, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Colours in place of photos.
    let skies = [
        (0x0e_74_90, 0xa7_f3_d0),
        (0x7c_2d_12, 0xfd_ba_74),
        (0x31_2e_81, 0xf9_a8_d5),
        (0x14_53_2d, 0xfd_e0_47),
        (0x1e_3a_8a, 0xba_e6_fd),
    ];
    let pictures = skies.map(|(from, to)| {
        let colors = [hex(from), hex(to)];
        let colors = GradientStops::even(&colors);
        let sky = LinearGradient::new(Offset::ZERO, Offset::new(40.0, 104.0), colors);
        Container::new().background(sky)
    });
    PaperFan::new("Photos of the trip", pictures, Signal::new(true)).into()
}
