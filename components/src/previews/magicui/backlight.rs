use crate::ui::{magicui::backlight::Backlight, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new()
        .width(300.0)
        .height(170.0)
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(300.0, 170.0),
            GradientStops::even(&[hex(0x06_b6_d4), hex(0x7c_3a_ed), hex(0xf9_73_15)]),
        ));
    Backlight::new(picture).into()
}
