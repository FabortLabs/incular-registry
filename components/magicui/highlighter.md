# Highlighter

Marks on text as if drawn by hand: circles, underlines, boxes and more.

```sh
cargo incular add magicui/highlighter
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::{
    magicui::highlighter::{Highlighter, Stroke},
    theme::{Theme, hex},
};
use incular::prelude::*;

fn word(kind: Stroke, color: Color, word: &'static str) -> Widget {
    let word = Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(24.0);
        Text::new(word).style(style).into()
    });
    Highlighter::new(kind, word).color(color).into()
}

pub fn preview() -> Widget {
    Wrap::new([
        word(Stroke::Circle, hex(0xef_44_44), "around"),
        word(Stroke::Underline, hex(0x3b_82_f6), "underlined"),
        word(Stroke::Box, hex(0x22_c5_5e), "boxed"),
        word(Stroke::StrikeThrough, hex(0xf9_73_15), "struck"),
        word(Stroke::CrossedOff, hex(0xa8_55_f7), "crossed off"),
        word(Stroke::Bracket, hex(0x06_b6_d4), "set apart"),
    ])
    .spacing(36.0)
    .run_spacing(36.0)
    .alignment(WrapAlignment::Center)
    .into()
}
```

## Examples

### Highlighted

With a broad pen, behind the words.

```rust
use crate::ui::{
    magicui::highlighter::{Highlighter, Stroke},
    theme::hex,
};
use incular::prelude::*;

pub fn highlight() -> Widget {
    let words =
        Text::new("What matters most").style(TextStyle::new().font_size(24.0).color(Color::BLACK));
    Highlighter::new(Stroke::Highlight, words)
        .color(hex(0xfd_e0_47))
        .into()
}
```

## ui/magicui/highlighter.rs

```rust
//! Marks on text as if drawn by hand: circles, underlines, boxes and more.

use super::super::{
    drawing::{behind, fade, over, scatter, stroke},
    letters::run,
    theme::hex,
};
use incular::prelude::*;
use std::{f32::consts::TAU, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Stroke {
    /// A broad line behind the text.
    #[default]
    Highlight,
    Underline,
    Box,
    Circle,
    StrikeThrough,
    CrossedOff,
    /// Around the text from the sides, and open above and below.
    Bracket,
}

/// It is drawn when it is first shown.
#[derive(Clone)]
pub struct Highlighter {
    child: Widget,
    kind: Stroke,
    color: Color,
    width: f32,
    duration: Duration,
}

impl Highlighter {
    /// `child` is one line of text.
    #[must_use]
    pub fn new(kind: Stroke, child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            kind,
            color: hex(0xff_d1_dc),
            width: 2.0,
            duration: Duration::from_millis(800),
        }
    }

    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// The width of the pen. A highlight is as wide as the text is high.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How long drawing takes.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

#[derive(PartialEq)]
struct Drawn {
    phase: f32,
    kind: Stroke,
    color: Color,
    width: f32,
}

/// The lines that the pen draws, one after the other.
fn lines(kind: Stroke, size: Size) -> Vec<Vec<Offset>> {
    let Size { width, height } = size;
    let at = Offset::new;
    match kind {
        Stroke::Highlight => vec![vec![at(-3.0, height / 2.0), at(width + 3.0, height / 2.0)]],
        Stroke::Underline => vec![
            vec![at(0.0, height), at(width, height - 1.0)],
            vec![at(width, height + 1.0), at(2.0, height + 3.0)],
        ],
        Stroke::StrikeThrough => {
            let middle = height * 0.55;
            vec![
                vec![at(-2.0, middle), at(width + 2.0, middle - 1.0)],
                vec![at(width + 1.0, middle + 1.0), at(0.0, middle + 2.0)],
            ]
        }
        Stroke::CrossedOff => vec![
            vec![at(-2.0, 0.0), at(width + 2.0, height)],
            vec![at(width + 2.0, 0.0), at(-2.0, height)],
        ],
        Stroke::Box => {
            let (left, top, right, bottom) = (-5.0, -2.0, width + 5.0, height + 2.0);
            vec![
                vec![at(left, top), at(right, top)],
                vec![at(right, top), at(right, bottom)],
                vec![at(right, bottom), at(left, bottom)],
                vec![at(left, bottom), at(left, top)],
            ]
        }
        Stroke::Bracket => {
            let (top, bottom, arm) = (-3.0, height + 3.0, 8.0);
            let side = |x: f32, arm: f32| {
                vec![
                    at(x + arm, top),
                    at(x, top),
                    at(x, bottom),
                    at(x + arm, bottom),
                ]
            };
            vec![side(-7.0, arm), side(width + 7.0, -arm)]
        }
        Stroke::Circle => {
            // A bit more than one turn, and not quite the same way.
            let turn = (0_u8..=54).map(|step| {
                let turned = f32::from(step) / 48.0;
                let (sin, cos) = turned.mul_add(TAU, -2.4).sin_cos();
                let out = turned.mul_add(0.05, 1.0);
                at(
                    (cos * out).mul_add(width / 2.0 + 10.0, width / 2.0),
                    (sin * out).mul_add(height / 2.0 + 5.0, height / 2.0),
                )
            });
            vec![turn.collect()]
        }
    }
}

fn draw(drawn: &Drawn, canvas: &mut Canvas, size: Size) {
    let lines = lines(drawn.kind, size);
    let paint = if drawn.kind == Stroke::Highlight {
        stroke(fade(drawn.color, 0.9), size.height * 0.9)
    } else {
        stroke(drawn.color, drawn.width)
    };
    let mut seed = 0_u16;
    let mut pen = Path::builder();
    for line in &lines {
        for (index, [from, to]) in line.array_windows().enumerate() {
            if index == 0 {
                pen.move_to(*from);
            }
            // A hand wavers a little, more on a long way.
            let length = (to.x - from.x).hypot(to.y - from.y);
            let waver = (length * 0.02).clamp(0.5, 3.0);
            seed = seed.wrapping_add(1);
            let away = |seed: u16| scatter(seed).mul_add(2.0, -1.0) * waver;
            let middle = from.lerp(to, 0.5);
            let bent = Offset::new(middle.x + away(seed), middle.y + away(seed ^ 0x101));
            pen.quadratic_to(bent, *to);
        }
    }
    let path = pen.build();
    let contours: Vec<_> = path.compute_metrics(false).collect();
    let whole: f32 = contours.iter().map(PathMetric::length).sum();
    let mut left = whole * drawn.phase;
    for contour in contours {
        let length = left.min(contour.length());
        if length > 0.0 {
            let part = Arc::new(contour.extract_path(0.0, length, true));
            canvas.draw_path(part, &paint, FillRule::NonZero);
        }
        left -= length;
    }
}

impl From<Highlighter> for Widget {
    fn from(value: Highlighter) -> Self {
        run(1.0, value.duration, move |phase| {
            let drawn = Drawn {
                phase: Curve::EaseInOut.transform(phase),
                kind: value.kind,
                color: value.color,
                width: value.width,
            };
            if value.kind == Stroke::Highlight {
                behind(value.child.clone(), drawn, draw)
            } else {
                over(value.child.clone(), drawn, draw)
            }
        })
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
