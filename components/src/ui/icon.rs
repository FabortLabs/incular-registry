//! The few glyphs the components need, drawn as strokes so they need no icon
//! font and follow any colour and size.

use incular::{prelude::*, widgets::ExcludeSemantics};
use std::sync::Arc;

/// A stroked glyph on a 24 by 24 grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Glyph {
    Check,
    Minus,
    Close,
    ChevronDown,
    ChevronRight,
    /// A filled circle: the mark of a selected radio button.
    Dot,
}

impl Glyph {
    /// The polylines that draw the glyph.
    const fn strokes(self) -> &'static [&'static [(f32, f32)]] {
        match self {
            Self::Check => &[&[(5.0, 12.5), (10.0, 17.5), (19.5, 7.0)]],
            Self::Minus => &[&[(5.0, 12.0), (19.0, 12.0)]],
            Self::Close => &[&[(6.0, 6.0), (18.0, 18.0)], &[(18.0, 6.0), (6.0, 18.0)]],
            Self::ChevronDown => &[&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]],
            Self::ChevronRight => &[&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]],
            Self::Dot => &[],
        }
    }
}

/// Draws `glyph` in a `size` by `size` box.
#[must_use]
pub fn icon(glyph: Glyph, size: f32, color: Color) -> Widget {
    ExcludeSemantics::new(CustomPaint::from_painter(
        Size::new(size, size),
        Painter { glyph, color },
    ))
    .into()
}

#[derive(PartialEq)]
struct Painter {
    glyph: Glyph,
    color: Color,
}

impl CustomPainter for Painter {
    fn paint(&self, size: Size) -> DisplayList {
        let scale = size.width.min(size.height) / 24.0;
        let mut canvas = Canvas::default();
        if self.glyph == Glyph::Dot {
            canvas.draw_circle(
                Offset::new(size.width / 2.0, size.height / 2.0),
                12.0 * scale,
                &Paint::new().color(self.color),
            );
        }
        let stroke = Stroke {
            width: (2.0 * scale).max(1.5),
            cap: LineCap::Round,
            join: LineJoin::Round,
            ..Stroke::default()
        };
        for points in self.glyph.strokes() {
            let points: Vec<Offset> = points
                .iter()
                .map(|&(x, y)| Offset::new(x * scale, y * scale))
                .collect();
            let mut path = Path::builder();
            path.add_polygon(&points, false);
            canvas.stroke_path(Arc::new(path.build()), self.color, stroke);
        }
        canvas.finish()
    }

    fn should_repaint(&self, old: &Self) -> bool {
        self != old
    }
}
