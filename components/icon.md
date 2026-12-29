# Icon

The few glyphs the components need, drawn as strokes so they need no icon font and follow any colour and size.

```sh
cargo incular add icon
```

- Works with incular 0.1.6

## ui/icon.rs

```rust
//! The few glyphs the components need, drawn as strokes so they need no icon
//! font and follow any colour and size.

use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::sync::Arc;

/// A stroked glyph on a 24 by 24 grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Glyph {
    Check,
    Minus,
    Close,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    ChevronLeft,
    Plus,
    Grip,
    Play,
    Pause,
    /// To the next track.
    Next,
    /// Back to the previous track.
    Previous,
    Volume,
    VolumeOff,
    Ellipsis,
    Star,
    StarFilled,
    Folder,
    File,
    Sun,
    Moon,
    /// A computer screen.
    Monitor,
    /// A filled circle: the mark of a selected radio button.
    Dot,
}

const STAR: &[(f32, f32)] = &[
    (12.0, 3.0),
    (14.8, 8.7),
    (21.0, 9.6),
    (16.5, 14.0),
    (17.6, 20.2),
    (12.0, 17.3),
    (6.4, 20.2),
    (7.5, 14.0),
    (3.0, 9.6),
    (9.2, 8.7),
    (12.0, 3.0),
];

const SPEAKER: &[(f32, f32)] = &[
    (3.0, 9.5),
    (7.0, 9.5),
    (12.0, 5.0),
    (12.0, 19.0),
    (7.0, 14.5),
    (3.0, 14.5),
    (3.0, 9.5),
];

impl Glyph {
    /// The polylines that draw the glyph.
    #[expect(clippy::too_many_lines, reason = "it is a table of shapes")]
    const fn strokes(self) -> &'static [&'static [(f32, f32)]] {
        match self {
            Self::Check => &[&[(5.0, 12.5), (10.0, 17.5), (19.5, 7.0)]],
            Self::Minus => &[&[(5.0, 12.0), (19.0, 12.0)]],
            Self::Close => &[&[(6.0, 6.0), (18.0, 18.0)], &[(18.0, 6.0), (6.0, 18.0)]],
            Self::ChevronDown => &[&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]],
            Self::ChevronUp => &[&[(6.0, 15.0), (12.0, 9.0), (18.0, 15.0)]],
            Self::ChevronLeft => &[&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]],
            Self::Plus => &[&[(5.0, 12.0), (19.0, 12.0)], &[(12.0, 5.0), (12.0, 19.0)]],
            // A stroke this short is a round dot.
            Self::Ellipsis => &[
                &[(5.0, 12.0), (5.01, 12.0)],
                &[(12.0, 12.0), (12.01, 12.0)],
                &[(19.0, 12.0), (19.01, 12.0)],
            ],
            Self::Star | Self::StarFilled => &[STAR],
            Self::Folder => &[&[
                (3.0, 19.0),
                (3.0, 5.0),
                (9.0, 5.0),
                (11.0, 8.0),
                (21.0, 8.0),
                (21.0, 19.0),
                (3.0, 19.0),
            ]],
            Self::File => &[
                &[
                    (14.0, 3.0),
                    (5.0, 3.0),
                    (5.0, 21.0),
                    (19.0, 21.0),
                    (19.0, 8.0),
                    (14.0, 3.0),
                ],
                &[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)],
            ],
            Self::Sun => &[
                &[
                    (16.0, 12.0),
                    (14.8, 14.8),
                    (12.0, 16.0),
                    (9.2, 14.8),
                    (8.0, 12.0),
                    (9.2, 9.2),
                    (12.0, 8.0),
                    (14.8, 9.2),
                    (16.0, 12.0),
                ],
                &[(12.0, 2.0), (12.0, 4.0)],
                &[(12.0, 20.0), (12.0, 22.0)],
                &[(2.0, 12.0), (4.0, 12.0)],
                &[(20.0, 12.0), (22.0, 12.0)],
                &[(5.0, 5.0), (6.3, 6.3)],
                &[(17.7, 17.7), (19.0, 19.0)],
                &[(5.0, 19.0), (6.3, 17.7)],
                &[(17.7, 6.3), (19.0, 5.0)],
            ],
            Self::Moon => &[&[
                (12.0, 3.0),
                (10.0, 6.5),
                (10.2, 10.0),
                (12.5, 13.0),
                (16.5, 14.5),
                (21.0, 13.0),
                (19.0, 17.5),
                (15.5, 20.2),
                (11.0, 20.7),
                (6.5, 18.8),
                (3.7, 15.0),
                (3.3, 10.5),
                (5.2, 6.3),
                (8.5, 3.8),
                (12.0, 3.0),
            ]],
            Self::Monitor => &[
                &[
                    (3.0, 4.0),
                    (21.0, 4.0),
                    (21.0, 16.0),
                    (3.0, 16.0),
                    (3.0, 4.0),
                ],
                &[(12.0, 16.0), (12.0, 20.0)],
                &[(8.0, 20.0), (16.0, 20.0)],
            ],
            Self::Grip => &[
                &[(9.0, 5.0), (9.0, 5.1)],
                &[(15.0, 5.0), (15.0, 5.1)],
                &[(9.0, 12.0), (9.0, 12.1)],
                &[(15.0, 12.0), (15.0, 12.1)],
                &[(9.0, 19.0), (9.0, 19.1)],
                &[(15.0, 19.0), (15.0, 19.1)],
            ],
            Self::Play => &[&[(7.0, 4.0), (19.0, 12.0), (7.0, 20.0), (7.0, 4.0)]],
            Self::Pause => &[&[(8.0, 5.0), (8.0, 19.0)], &[(16.0, 5.0), (16.0, 19.0)]],
            Self::Next => &[
                &[(5.0, 4.0), (15.0, 12.0), (5.0, 20.0), (5.0, 4.0)],
                &[(19.0, 5.0), (19.0, 19.0)],
            ],
            Self::Previous => &[
                &[(19.0, 4.0), (9.0, 12.0), (19.0, 20.0), (19.0, 4.0)],
                &[(5.0, 5.0), (5.0, 19.0)],
            ],
            Self::Volume => &[
                SPEAKER,
                &[(15.5, 9.0), (16.7, 12.0), (15.5, 15.0)],
                &[(18.5, 6.0), (21.0, 12.0), (18.5, 18.0)],
            ],
            Self::VolumeOff => &[
                SPEAKER,
                &[(16.0, 9.5), (21.0, 14.5)],
                &[(21.0, 9.5), (16.0, 14.5)],
            ],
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
            let path = Arc::new(path.build());
            if self.glyph == Glyph::StarFilled {
                canvas.fill_path(path.clone(), self.color, FillRule::NonZero);
            }
            canvas.stroke_path(path, self.color, stroke);
        }
        canvas.finish()
    }

    fn should_repaint(&self, old: &Self) -> bool {
        self != old
    }
}
```
