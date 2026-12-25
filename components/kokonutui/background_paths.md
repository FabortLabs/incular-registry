# Background paths

Many fine lines side by side that sweep across, with light running along.

```sh
cargo incular add kokonutui/background_paths
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{kokonutui::background_paths::BackgroundPaths, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::from(Builder::new(|context: &BuildContext<'_>| {
        let words = Text::new("Background paths");
        let words = words.style(Theme::title(Theme::of(context).foreground));
        lines(BackgroundPaths::new(), Center::new(words).into())
    }))
}

fn lines(lines: BackgroundPaths, over: Widget) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new([
            Positioned::fill(lines),
            Positioned::fill(over),
        ]))
        .into()
}
```

## Examples

### Colour and number

```rust
use crate::ui::{kokonutui::background_paths::BackgroundPaths, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    let few = BackgroundPaths::new().color(hex(0x0063_66f1)).lines(14);
    lines(few, SizedBox::shrink().into())
}

fn lines(lines: BackgroundPaths, over: Widget) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new([
            Positioned::fill(lines),
            Positioned::fill(over),
        ]))
        .into()
}
```

## ui/kokonutui/background_paths.rs

```rust
//! Many fine lines side by side that sweep across, with light running along.

use super::super::{
    drawing::{fade, filling, scatter, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{sync::Arc, time::Duration};

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug)]
pub struct BackgroundPaths {
    color: Option<Color>,
    lines: u8,
    period: Duration,
}

impl BackgroundPaths {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: None,
            lines: 28,
            period: Duration::from_secs(12),
        }
    }

    /// Defaults to the colour of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How many go each way. Defaults to 28.
    #[must_use]
    pub const fn lines(mut self, lines: u8) -> Self {
        self.lines = lines;
        self
    }

    /// How long the light takes. Defaults to 12 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl Default for BackgroundPaths {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq)]
struct Lines {
    color: Color,
    count: u8,
    phase: f32,
}

fn draw(lines: &Lines, canvas: &mut Canvas, size: Size) {
    let (wide, high) = (size.width, size.height);
    for (side, flipped) in [(0_u16, false), (1, true)] {
        for line in 0..lines.count {
            let along = f32::from(line) / f32::from(lines.count);
            let x = |share: f32| {
                if flipped {
                    share.mul_add(-wide, wide)
                } else {
                    share * wide
                }
            };
            let y = |share: f32| along.mul_add(0.55, share) * high;
            let mut path = Path::builder();
            path.move_to(Offset::new(x(along.mul_add(0.3, -0.2)), y(-0.35)));
            path.cubic_to(
                Offset::new(x(along.mul_add(0.3, 0.05)), y(0.45)),
                Offset::new(x(along.mul_add(0.3, 0.45)), y(0.1)),
                Offset::new(x(along.mul_add(0.2, 0.6)), y(0.5)),
            );
            path.cubic_to(
                Offset::new(x(along.mul_add(0.2, 0.75)), y(0.8)),
                Offset::new(x(along.mul_add(0.2, 0.85)), y(0.9)),
                Offset::new(x(along.mul_add(0.2, 1.05)), y(1.15)),
            );
            let path = Arc::new(path.build());
            let width = along.mul_add(0.9, 0.5);
            let faint = stroke(fade(lines.color, along.mul_add(0.08, 0.05)), width);
            canvas.draw_path(path.clone(), &faint, FillRule::NonZero);
            let Some(way) = path.compute_metrics(false).next() else {
                continue;
            };
            let start = scatter(u16::from(line) * 2 + side);
            let head = (lines.phase + start).fract() * way.length() * 1.4;
            let tail = way.length().mul_add(-0.4, head);
            let (from, to) = (tail.max(0.0), head.min(way.length()));
            if to > from {
                let lit = Arc::new(way.extract_path(from, to, true));
                let light = stroke(fade(lines.color, along.mul_add(0.25, 0.18)), width);
                canvas.draw_path(lit, &light, FillRule::NonZero);
            }
        }
    }
}

impl From<BackgroundPaths> for Widget {
    fn from(value: BackgroundPaths) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let count = value.lines;
            let lines = Looping::new(value.period, move |phase| {
                filling(
                    Lines {
                        color,
                        count,
                        phase,
                    },
                    draw,
                )
            });
            IgnorePointer::new(ExcludeSemantics::new(ClipRect::new(lines))).into()
        })
        .into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
