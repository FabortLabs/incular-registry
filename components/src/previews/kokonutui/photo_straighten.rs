use crate::ui::{drawing::filling, kokonutui::photo_straighten::PhotoStraighten, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
};
use std::sync::Arc;

pub fn preview() -> Widget {
    example(0.0)
}

/// Turned
pub fn turned() -> Widget {
    example(5.8)
}

fn example(degrees: f32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(degrees),
        |degrees, _| PhotoStraighten::new(hills(), Size::new(360.0, 230.0), degrees.clone()).into(),
    )
}

/// Hills by the sea, photographed at a slant.
fn hills() -> Widget {
    filling((), |(), canvas, size| {
        let all = Rect::from_origin_size(Offset::ZERO, size);
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            GradientStops::even(&[hex(0x0060_a5fa), hex(0x00fd_e68a)]),
        );
        canvas.draw_rect(all, &Paint::new().brush(sky));
        let mut shape = |points: &[(f32, f32)], color: Color| {
            let points: Vec<Offset> = points
                .iter()
                .map(|(x, y)| Offset::new(x * size.width, y * size.height))
                .collect();
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            let paint = Paint::new().color(color);
            canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
        };
        let hills = [
            (0.0, 0.7),
            (0.2, 0.42),
            (0.38, 0.6),
            (0.62, 0.3),
            (1.0, 0.6),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        shape(&hills, hex(0x0033_4155));
        shape(
            &[(0.0, 0.68), (1.0, 0.52), (1.0, 1.0), (0.0, 1.0)],
            hex(0x000e_7490),
        );
    })
}
