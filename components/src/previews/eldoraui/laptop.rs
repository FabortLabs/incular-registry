use crate::ui::{eldoraui::laptop::Laptop, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // A picture of your app goes here.
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 200.0),
        GradientStops::even(&[hex(0x0e_74_90), hex(0x4f_46_e5)]),
    );
    Laptop::new(Container::new().background(screen)).into()
}
