# Marks

More stroked marks: thumbs, arrows, notices and tools.

```sh
cargo incular add marks
```

- Works with incular 0.1.6
- Also adds: drawing

## ui/marks.rs

```rust
//! More stroked marks: thumbs, arrows, notices and tools.

use super::drawing::{drawing, square, stroke};
use incular::{prelude::*, rendering::FillRule};

/// A mark on a 24 by 24 grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    ArrowUp,
    ArrowRight,
    /// A filled square.
    Stop,
    ThumbUp,
    ThumbDown,
    /// An i in a circle.
    Info,
    /// An exclamation mark in a triangle.
    Warning,
    /// An exclamation mark in a circle.
    Alert,
    /// A tick in a circle.
    Done,
    /// A cross in a circle.
    Failed,
    /// Three sliders.
    Settings,
    Paperclip,
    /// An arrow up into a tray.
    Upload,
    ArrowDown,
    ArrowLeft,
    /// An arrow that goes round.
    Retry,
    /// A window with a panel at its side.
    Panel,
    /// A magnifying glass.
    Search,
    Pencil,
    /// A bin.
    Trash,
    /// A drawing pin.
    Pin,
}

type Line = &'static [(f32, f32)];

/// The lines of a mark, and the radius of the circle around it.
type Shape = (&'static [Line], Option<f32>);

/// Most of a circle, from the arrowhead on.
const ROUND: Line = &[
    (3.5, 8.9),
    (5.1, 6.2),
    (7.5, 4.2),
    (10.4, 3.1),
    (13.6, 3.1),
    (16.5, 4.2),
    (18.9, 6.2),
    (20.5, 8.9),
    (21.0, 12.0),
    (20.5, 15.1),
    (18.9, 17.8),
    (16.5, 19.8),
    (13.6, 20.9),
    (10.4, 20.9),
    (7.5, 19.8),
    (5.1, 17.8),
    (3.5, 15.1),
];

const THUMB: &[Line] = &[
    &[(7.0, 10.0), (7.0, 21.0)],
    &[
        (7.0, 10.0),
        (11.5, 2.5),
        (13.8, 3.3),
        (14.7, 5.5),
        (13.8, 9.5),
        (20.0, 9.5),
        (21.6, 11.4),
        (19.4, 19.5),
        (17.5, 21.0),
        (3.0, 21.0),
        (3.0, 10.0),
        (7.0, 10.0),
    ],
];

const DOWN: &[Line] = &[
    &[(12.0, 5.0), (12.0, 19.0)],
    &[(5.0, 12.0), (12.0, 19.0), (19.0, 12.0)],
];

const LEFT: &[Line] = &[
    &[(19.0, 12.0), (5.0, 12.0)],
    &[(12.0, 5.0), (5.0, 12.0), (12.0, 19.0)],
];

const RETRY: &[Line] = &[ROUND, &[(3.0, 4.0), (3.0, 9.0), (8.0, 9.0)]];

const PANEL: &[Line] = &[
    &[
        (4.0, 3.5),
        (20.0, 3.5),
        (21.0, 4.5),
        (21.0, 19.5),
        (20.0, 20.5),
        (4.0, 20.5),
        (3.0, 19.5),
        (3.0, 4.5),
        (4.0, 3.5),
    ],
    &[(9.0, 3.5), (9.0, 20.5)],
];

const TRASH: &[Line] = &[
    &[(4.0, 7.0), (20.0, 7.0)],
    &[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)],
    &[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)],
    &[(10.0, 11.0), (10.0, 16.0)],
    &[(14.0, 11.0), (14.0, 16.0)],
];

const PIN: &[Line] = &[
    &[(12.0, 16.0), (12.0, 22.0)],
    &[(8.0, 3.0), (16.0, 3.0)],
    &[
        (9.0, 3.0),
        (9.0, 10.0),
        (5.0, 16.0),
        (19.0, 16.0),
        (15.0, 10.0),
        (15.0, 3.0),
    ],
];

const PENCIL: &[Line] = &[
    &[
        (4.0, 20.0),
        (5.0, 15.5),
        (16.5, 4.0),
        (20.0, 7.5),
        (8.5, 19.0),
        (4.0, 20.0),
    ],
    &[(14.0, 6.5), (17.5, 10.0)],
];

const SEARCH: &[Line] = &[
    &[
        (18.0, 11.0),
        (17.5, 13.7),
        (15.9, 15.9),
        (13.7, 17.5),
        (11.0, 18.0),
        (8.3, 17.5),
        (6.1, 15.9),
        (4.5, 13.7),
        (4.0, 11.0),
        (4.5, 8.3),
        (6.1, 6.1),
        (8.3, 4.5),
        (11.0, 4.0),
        (13.7, 4.5),
        (15.9, 6.1),
        (17.5, 8.3),
        (18.0, 11.0),
    ],
    &[(16.0, 16.0), (20.5, 20.5)],
];

impl Mark {
    const fn shape(self) -> Shape {
        match self {
            Self::ArrowUp => (
                &[
                    &[(12.0, 19.0), (12.0, 5.0)],
                    &[(6.0, 11.0), (12.0, 5.0), (18.0, 11.0)],
                ],
                None,
            ),
            Self::ArrowDown => (DOWN, None),
            Self::ArrowLeft => (LEFT, None),
            Self::Retry => (RETRY, None),
            Self::Panel => (PANEL, None),
            Self::Search => (SEARCH, None),
            Self::Pencil => (PENCIL, None),
            Self::Trash => (TRASH, None),
            Self::Pin => (PIN, None),
            Self::ArrowRight => (
                &[
                    &[(5.0, 12.0), (19.0, 12.0)],
                    &[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)],
                ],
                None,
            ),
            Self::Stop => (
                &[&[
                    (7.0, 7.0),
                    (17.0, 7.0),
                    (17.0, 17.0),
                    (7.0, 17.0),
                    (7.0, 7.0),
                ]],
                None,
            ),
            Self::ThumbUp | Self::ThumbDown => (THUMB, None),
            // A stroke this short is a round dot.
            Self::Info => (
                &[&[(12.0, 11.5), (12.0, 16.0)], &[(12.0, 8.0), (12.01, 8.0)]],
                Some(9.5),
            ),
            Self::Alert => (
                &[&[(12.0, 8.0), (12.0, 12.5)], &[(12.0, 16.0), (12.01, 16.0)]],
                Some(9.5),
            ),
            Self::Warning => (
                &[
                    &[(12.0, 3.5), (22.0, 20.5), (2.0, 20.5), (12.0, 3.5)],
                    &[(12.0, 10.0), (12.0, 14.0)],
                    &[(12.0, 17.2), (12.01, 17.2)],
                ],
                None,
            ),
            Self::Done => (&[&[(8.0, 12.3), (11.0, 15.2), (16.2, 9.4)]], Some(9.5)),
            Self::Failed => (
                &[&[(9.0, 9.0), (15.0, 15.0)], &[(15.0, 9.0), (9.0, 15.0)]],
                Some(9.5),
            ),
            Self::Settings => (
                &[
                    &[(3.0, 6.0), (21.0, 6.0)],
                    &[(15.0, 3.5), (15.0, 8.5)],
                    &[(3.0, 12.0), (21.0, 12.0)],
                    &[(8.0, 9.5), (8.0, 14.5)],
                    &[(3.0, 18.0), (21.0, 18.0)],
                    &[(13.0, 15.5), (13.0, 20.5)],
                ],
                None,
            ),
            Self::Paperclip => (
                &[&[
                    (20.5, 11.5),
                    (12.0, 20.0),
                    (8.5, 21.0),
                    (5.0, 19.5),
                    (3.5, 16.0),
                    (4.5, 12.5),
                    (13.0, 4.0),
                    (15.5, 3.2),
                    (18.0, 4.5),
                    (18.8, 7.0),
                    (18.0, 9.2),
                    (10.0, 17.0),
                    (8.2, 17.0),
                    (7.6, 15.2),
                    (8.2, 14.0),
                    (15.0, 7.2),
                ]],
                None,
            ),
            Self::Upload => (
                &[
                    &[(12.0, 15.0), (12.0, 4.0)],
                    &[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)],
                    &[(4.0, 15.0), (4.0, 20.0), (20.0, 20.0), (20.0, 15.0)],
                ],
                None,
            ),
        }
    }
}

/// Draws `mark` in a `size` by `size` box.
#[must_use]
pub fn mark(mark: Mark, size: f32, color: Color) -> Widget {
    drawing(
        Size::new(size, size),
        (mark, color),
        |(mark, color), canvas, size| draw(*mark, *color, canvas, size),
    )
}

fn draw(mark: Mark, color: Color, canvas: &mut Canvas, size: Size) {
    let scale = size.width.min(size.height) / 24.0;
    let paint = stroke(color, (2.0 * scale).max(1.5));
    let (lines, circle) = mark.shape();
    for line in lines {
        let points: Vec<Offset> = line
            .iter()
            .map(|&(x, y)| {
                let y = if mark == Mark::ThumbDown { 24.0 - y } else { y };
                Offset::new(x * scale, y * scale)
            })
            .collect();
        let mut path = Path::builder();
        path.add_polygon(&points, false);
        let path = std::sync::Arc::new(path.build());
        if mark == Mark::Stop {
            canvas.fill_path(path.clone(), color, FillRule::NonZero);
        }
        canvas.draw_path(path, &paint, FillRule::NonZero);
    }
    if let Some(radius) = circle {
        let middle = Offset::new(12.0 * scale, 12.0 * scale);
        canvas.draw_oval(square(middle, radius * scale), &paint);
    }
}
```
