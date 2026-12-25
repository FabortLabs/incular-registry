use crate::ui::{magicui::pixel_image::PixelImage, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sunset = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 220.0),
        GradientStops::even(&[hex(0x31_2e_81), hex(0xdb_27_77), hex(0xfb_92_3c)]),
    );
    let picture = Container::new()
        .width(330.0)
        .height(220.0)
        .background(sunset);
    PixelImage::new(picture).into()
}
