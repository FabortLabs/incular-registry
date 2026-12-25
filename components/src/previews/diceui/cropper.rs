use crate::ui::{
    diceui::cropper::{Crop, CropShape, Cropper},
    drawing::filling,
    theme::hex,
};
use incular::prelude::*;

/// Stands in for a photo, twice as wide as high: the app uses `Image::asset`
/// or `Image::network`.
fn photo() -> Widget {
    fn draw(colors: &[u32; 3], canvas: &mut Canvas, size: Size) {
        let band = |top: f32, bottom: f32| {
            Rect::from_origin_size(
                Offset::new(0.0, size.height * top),
                Size::new(size.width, size.height * (bottom - top)),
            )
        };
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(band(0.0, 0.65), &paint(colors[0]));
        canvas.draw_rect(band(0.6, 1.0), &paint(colors[1]));
        let at = |x: f32, y: f32| Offset::new(size.width * x, size.height * y);
        canvas.draw_circle(at(0.62, 0.3), size.height * 0.13, &paint(colors[2]));
        canvas.draw_circle(at(0.3, 0.95), size.height * 0.45, &paint(0x16_a3_4a));
        canvas.draw_circle(at(0.8, 1.05), size.height * 0.5, &paint(0x16_65_34));
    }
    filling([0x7d_d3_fc, 0x4a_de_80, 0xfd_e0_47], draw)
}

fn cropper(label: &str) -> Cropper {
    Cropper::new(label, photo(), 2.0, Signal::new(Crop::default()))
}

fn sized(cropper: Cropper) -> Widget {
    SizedBox::new().width(360.0).child(cropper).into()
}

/// Drag the picture, or roll the wheel on it.
pub fn preview() -> Widget {
    sized(cropper("Part of the photo"))
}

/// A circle
pub fn circle() -> Widget {
    sized(cropper("Your picture").shape(CropShape::Circle))
}

/// A wide frame
///
/// The text says which part of the picture is in the frame.
pub fn wide() -> Widget {
    let cropper = cropper("Banner").aspect(16.0 / 9.0).height(220.0);
    let part = cropper.clone();
    let text = Builder::new(move |_| {
        let area = part.area();
        let percent = |part: f32| format!("{:.0} %", part * 100.0);
        Text::new(format!(
            "Left {}, top {}, width {}, height {}",
            percent(area.left),
            percent(area.top),
            percent(area.width),
            percent(area.height),
        ))
        .into()
    });
    Column::new([sized(cropper), text.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
