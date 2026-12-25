use crate::ui::{eldoraui::phone::Phone, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // A picture of your app goes here.
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(200.0, 400.0),
        GradientStops::even(&[hex(0x4f_46_e5), hex(0xec_48_99)]),
    );
    Phone::new(Container::new().background(screen)).into()
}
