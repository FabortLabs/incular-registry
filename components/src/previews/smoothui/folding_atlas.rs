use crate::ui::{smoothui::folding_atlas::FoldingAtlas, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    atlas(true)
}

/// Folded
pub fn folded() -> Widget {
    atlas(false)
}

fn atlas(open: bool) -> Widget {
    FoldingAtlas::new("Map of the bay", map(), Signal::new(open)).into()
}

/// A bay with an island, some depths and a route.
fn map() -> Widget {
    use crate::ui::drawing::{dashes, filling, stroke};
    filling((), |(), canvas, size| {
        let at = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().color(hex(0xdc_ef_f5)));
        for depth in 1..=5_u8 {
            let deep = f32::from(depth);
            let line = stroke(hex(0x9c_c9_da), 1.0);
            canvas.draw_circle(at(0.62, 0.45), deep.mul_add(24.0, 26.0), &line);
        }
        let land = Paint::new().color(hex(0xe9_dc_b4));
        let shore = stroke(hex(0xa3_8f_55), 1.5);
        for (x, y, radius) in [(0.02, 1.0, 110.0), (0.62, 0.45, 34.0), (0.95, 0.0, 60.0)] {
            canvas.draw_circle(at(x, y), radius, &land);
            canvas.draw_circle(at(x, y), radius, &shore);
        }
        let route = [at(0.2, 0.6), at(0.38, 0.3), at(0.7, 0.2), at(0.82, 0.24)];
        for [from, to] in dashes(&route, 7.0, 5.0) {
            canvas.draw_line(from, to, &stroke(hex(0xb9_1c_1c), 2.0));
        }
    })
}
