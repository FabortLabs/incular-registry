use crate::ui::{magicui::noise_texture::NoiseTexture, theme::hex};
use incular::{
    config::StackFit,
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = Container::new().background(LinearGradient::new(
        Offset::ZERO,
        Offset::new(480.0, 300.0),
        GradientStops::even(&[hex(0xf9_73_15), hex(0x7c_3a_ed)]),
    ));
    Stack::new([Widget::from(sky), NoiseTexture::new().opacity(0.5).into()])
        .fit(StackFit::Expand)
        .into()
}
