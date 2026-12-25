use crate::ui::{
    theme::hex,
    uilayouts::masked_picture::{MaskedPicture, PictureShape},
};
use incular::prelude::*;

// Your pictures go here.
fn picture() -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(160.0, 200.0),
        GradientStops::even(&[hex(0x7c_3a_ed), hex(0xf4_72_b6), hex(0xfb_bf_24)]),
    );
    Container::new().background(light).into()
}

fn sample(shape: PictureShape, size: Size) -> Widget {
    MaskedPicture::new("A sunset", picture(), shape)
        .size(size)
        .into()
}

pub fn preview() -> Widget {
    sample(PictureShape::Flower, Size::new(200.0, 200.0))
}

/// Every shape
pub fn shapes() -> Widget {
    let size = Size::new(110.0, 110.0);
    Wrap::new([
        sample(PictureShape::Blob, size),
        sample(PictureShape::Flower, size),
        sample(PictureShape::Hexagon, size),
        sample(PictureShape::Arch, size),
        sample(PictureShape::Leaf, size),
        sample(PictureShape::Ticket, size),
    ])
    .spacing(20.0)
    .run_spacing(20.0)
    .into()
}
