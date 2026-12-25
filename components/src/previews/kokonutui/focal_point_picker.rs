use crate::ui::{
    drawing::{filling, square},
    kokonutui::focal_point_picker::FocalPointPicker,
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

const SIZE: Size = Size {
    width: 320.0,
    height: 200.0,
};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Offset::new(0.72, 0.35)),
        |point, _| FocalPointPicker::new("Focal point", SIZE, point.clone(), sunset).into(),
    )
}

/// A sun over the sea.
fn sunset() -> Widget {
    filling((), |(), canvas, size| {
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            GradientStops::even(&[hex(0x0031_2e81), hex(0x00f4_72b6), hex(0x00fd_ba74)]),
        );
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().brush(sky));
        let sun = Offset::new(size.width * 0.72, size.height * 0.35);
        let light = Paint::new().color(hex(0x00fe_f3c7));
        canvas.draw_oval(square(sun, size.height * 0.13), &light);
        let sea = Rect::from_origin_size(
            Offset::new(0.0, size.height * 0.7),
            Size::new(size.width, size.height * 0.3),
        );
        canvas.draw_rect(sea, &Paint::new().color(hex(0x001e_1b4b)));
    })
}
