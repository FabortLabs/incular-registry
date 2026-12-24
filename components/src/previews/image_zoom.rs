use crate::ui::{image_zoom::ImageZoom, theme::hex};
use incular::prelude::*;

/// Stands in for a photo: the app uses `Image::asset` or `Image::network`.
fn hills() -> Widget {
    let band = |color, flex| Expanded::new(Container::new().color(hex(color))).flex(flex);
    Column::new([
        band(0x7d_d3_fc, 4),
        band(0x4a_de_80, 2),
        band(0x16_65_34, 1),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .into()
}

pub fn preview() -> Widget {
    let thumbnail = Container::new().width(240.0).height(160.0).child(hills());
    ImageZoom::new("green hills", 1.5, thumbnail, |_| hills()).into()
}
