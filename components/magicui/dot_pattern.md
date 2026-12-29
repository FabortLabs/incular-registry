# Dot pattern

A grid of dots for a background, which can glow.

```sh
cargo incular add magicui/dot_pattern
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::dot_pattern::DotPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    DotPattern::new().radius(1.5).glow(true).into()
}
```

## Examples

### Plain

Without the glow.

```rust
use crate::ui::magicui::dot_pattern::DotPattern;
use incular::prelude::*;

pub fn plain() -> Widget {
    DotPattern::new().spacing(24.0).into()
}
```

## ui/magicui/dot_pattern.rs

```rust
//! A grid of dots for a background, which can glow.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct DotPattern {
    spacing: f32,
    radius: f32,
    glow: bool,
}

impl Default for DotPattern {
    fn default() -> Self {
        Self::new()
    }
}

impl DotPattern {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            spacing: 16.0,
            radius: 1.0,
            glow: false,
        }
    }

    /// The distance from dot to dot. It is at least 4, so that a mistake
    /// cannot ask for millions of dots.
    #[must_use]
    pub const fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(4.0);
        self
    }

    /// The radius of a dot.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Lets every dot brighten and grow in its own time.
    #[must_use]
    pub const fn glow(mut self, glow: bool) -> Self {
        self.glow = glow;
        self
    }
}

#[derive(PartialEq)]
struct Dots {
    spacing: f32,
    radius: f32,
    color: Color,
    glow: Option<f32>,
}

fn draw(dots: &Dots, canvas: &mut Canvas, size: Size) {
    let places = |end: f32| {
        (0_u16..)
            .map(|index| (f32::from(index) + 0.5) * dots.spacing)
            .take_while(move |place| *place < end)
    };
    let dots_at = places(size.height).flat_map(|y| places(size.width).map(move |x| (x, y)));
    for ((x, y), seed) in dots_at.zip((0_u16..=u16::MAX).cycle()) {
        let (opacity, scale) = dots.glow.map_or((0.5, 1.0), |phase| {
            // A whole number of pulses, so the loop has no seam.
            let pulses = scatter(seed).mul_add(2.0, 1.0).floor();
            let wave = (phase.mul_add(pulses, scatter(seed ^ 0x5555)) * TAU).sin();
            let level = f32::midpoint(wave, 1.0);
            (level.mul_add(0.6, 0.4), level.mul_add(0.5, 1.0))
        });
        let paint = Paint::new().color(fade(dots.color, opacity));
        canvas.draw_circle(Offset::new(x, y), dots.radius * scale, &paint);
    }
}

impl From<DotPattern> for Widget {
    fn from(value: DotPattern) -> Self {
        Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            let dots = move |glow| {
                let dots = Dots {
                    spacing: value.spacing,
                    radius: value.radius,
                    color,
                    glow,
                };
                filling(dots, draw)
            };
            if value.glow {
                Looping::new(Duration::from_secs(5), move |phase| dots(Some(phase))).into()
            } else {
                dots(None)
            }
        })
        .into()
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
