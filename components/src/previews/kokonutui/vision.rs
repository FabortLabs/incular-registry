use crate::ui::{
    drawing::{filling, square},
    kokonutui::vision::{Found, Vision},
    theme::hex,
};
use incular::{prelude::*, rendering::FillRule};
use std::sync::Arc;

pub fn preview() -> Widget {
    let found = [
        Found::new("Boat", [0.12, 0.38, 0.3, 0.42], 97),
        Found::new("Lighthouse", [0.7, 0.14, 0.14, 0.54], 94),
        Found::new("Sun", [0.46, 0.1, 0.13, 0.2], 88),
    ];
    Vision::new(harbour(), Size::new(380.0, 250.0), found).into()
}

/// A picture of a boat, a lighthouse and the sun.
fn harbour() -> Widget {
    filling((), |(), canvas, size| {
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(
            Rect::from_origin_size(Offset::ZERO, size),
            &paint(0x00fd_ba74),
        );
        let place = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
        canvas.draw_oval(square(place(0.525, 0.2), 20.0), &paint(0x00ff_f7ed));
        let sea = Size::new(size.width, size.height * 0.36);
        canvas.draw_rect(
            Rect::from_origin_size(place(0.0, 0.64), sea),
            &paint(0x000f_766e),
        );
        let mut shape = |points: &[(f32, f32)], color: u32| {
            let points: Vec<Offset> = points.iter().map(|(x, y)| place(*x, *y)).collect();
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            canvas.draw_path(Arc::new(path.build()), &paint(color), FillRule::NonZero);
        };
        shape(
            &[(0.14, 0.7), (0.4, 0.7), (0.35, 0.78), (0.18, 0.78)],
            0x007f_1d1d,
        );
        shape(&[(0.26, 0.4), (0.26, 0.67), (0.15, 0.67)], 0x00ff_fbeb);
        shape(&[(0.28, 0.45), (0.38, 0.67), (0.28, 0.67)], 0x00fe_f3c7);
        shape(
            &[(0.6, 0.64), (0.7, 0.58), (0.9, 0.58), (1.0, 0.64)],
            0x0044_403c,
        );
        shape(
            &[(0.745, 0.26), (0.795, 0.26), (0.82, 0.6), (0.72, 0.6)],
            0x00fa_fafa,
        );
        shape(
            &[(0.737, 0.36), (0.803, 0.36), (0.81, 0.46), (0.73, 0.46)],
            0x00dc_2626,
        );
        shape(&[(0.735, 0.26), (0.77, 0.17), (0.805, 0.26)], 0x00dc_2626);
    })
}
