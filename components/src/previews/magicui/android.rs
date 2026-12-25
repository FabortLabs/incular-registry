use crate::ui::{magicui::android::Android, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(180.0, 400.0),
        GradientStops::even(&[hex(0x05_96_69), hex(0x1e_40_af)]),
    );
    Android::new(Container::new().background(screen)).into()
}
