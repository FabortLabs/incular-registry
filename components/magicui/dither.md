# Dither

Moving patterns drawn in dots, as on a screen with two colours.

```sh
cargo incular add magicui/dither
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::dither::Dither;
use incular::prelude::*;

pub fn preview() -> Widget {
    Dither::default().into()
}
```

## Examples

### Ripple

```rust
use crate::ui::magicui::dither::{Dither, DitherPattern};
use incular::prelude::*;

pub fn ripple() -> Widget {
    Dither::new(DitherPattern::Ripple).into()
}
```

### Plasma

```rust
use crate::ui::{
    magicui::dither::{Dither, DitherPattern},
    theme::hex,
};
use incular::prelude::*;

pub fn plasma() -> Widget {
    Dither::new(DitherPattern::Plasma)
        .dot(6.0)
        .color(hex(0xa8_55_f7))
        .into()
}
```

### Swirl

```rust
use crate::ui::magicui::dither::{Dither, DitherPattern};
use incular::prelude::*;

pub fn swirl() -> Widget {
    Dither::new(DitherPattern::Swirl).dot(3.0).into()
}
```

### Sweep

```rust
use crate::ui::magicui::dither::{Dither, DitherPattern};
use incular::prelude::*;

pub fn sweep() -> Widget {
    Dither::new(DitherPattern::Sweep).into()
}
```

### Blobs

```rust
use crate::ui::{
    magicui::dither::{Dither, DitherPattern},
    theme::hex,
};
use incular::prelude::*;

pub fn blobs() -> Widget {
    Dither::new(DitherPattern::Blobs)
        .color(hex(0x10_b9_81))
        .into()
}
```

## ui/magicui/dither.rs

```rust
//! Moving patterns drawn in dots, as on a screen with two colours.

use super::super::{drawing::filling, motion::Looping, theme::Theme};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// What moves.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DitherPattern {
    #[default]
    Waves,
    /// Rings from the middle.
    Ripple,
    Plasma,
    /// Arms that turn around the middle.
    Swirl,
    /// A band that goes from side to side.
    Sweep,
    /// Two spots that melt into each other.
    Blobs,
}

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct Dither {
    pattern: DitherPattern,
    dot: f32,
    color: Option<Color>,
    period: Duration,
}

impl Default for Dither {
    fn default() -> Self {
        Self::new(DitherPattern::Waves)
    }
}

impl Dither {
    #[must_use]
    pub const fn new(pattern: DitherPattern) -> Self {
        Self {
            pattern,
            dot: 4.0,
            color: None,
            period: Duration::from_secs(8),
        }
    }

    /// The size of a dot, at least 2.
    #[must_use]
    pub const fn dot(mut self, size: f32) -> Self {
        self.dot = size.max(2.0);
        self
    }

    /// The default is the colour of quiet text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Dots {
    phase: f32,
    pattern: DitherPattern,
    dot: f32,
    color: Color,
}

/// Bayer's matrix: how bright the pattern must be, in sixteenths, for each
/// dot of a block to show.
const LEVELS: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// How bright the pattern is, from 0 to 1. `x` and `y` are 0 in the middle
/// and 1 at half the shorter side from there. Every term turns a whole number
/// of times, so the loop has no seam.
fn light(pattern: DitherPattern, phase: f32, x: f32, y: f32) -> f32 {
    let turn = phase * TAU;
    let wave = |angle: f32| f32::midpoint(angle.sin(), 1.0);
    let far = x.hypot(y);
    match pattern {
        DitherPattern::Waves => {
            let height = x.mul_add(2.5, turn).sin().mul_add(0.25, 0.1);
            let second = x.mul_add(4.0, -turn).sin() * 0.12;
            (y - height - second).mul_add(0.9, 0.4).clamp(0.0, 1.0)
        }
        DitherPattern::Ripple => wave(far.mul_add(9.0, -turn)) * far.mul_add(-0.5, 1.0).max(0.0),
        DitherPattern::Plasma => {
            let sum = x.mul_add(3.0, turn).sin()
                + y.mul_add(4.0, -turn).sin()
                + (x + y).mul_add(2.5, turn).sin()
                + far.mul_add(5.0, -turn).sin();
            sum.mul_add(0.125, 0.5)
        }
        DitherPattern::Swirl => {
            let angle = y.atan2(x);
            let arms = angle.mul_add(3.0, far.mul_add(5.0, -turn));
            wave(arms) * far.mul_add(-0.45, 1.0).max(0.0)
        }
        DitherPattern::Sweep => {
            let away = turn.sin().mul_add(-1.2, x).abs();
            away.mul_add(-0.8, 1.0).max(0.0)
        }
        DitherPattern::Blobs => {
            let spot = |angle: f32| {
                let (sin, cos) = angle.sin_cos();
                let away = cos.mul_add(-0.7, x).hypot(sin.mul_add(-0.35, y));
                0.12 / away.mul_add(away, 0.08)
            };
            (spot(turn) + spot(turn + TAU / 2.0)).min(1.0)
        }
    }
}

fn draw(dots: &Dots, canvas: &mut Canvas, size: Size) {
    let paint = Paint::new().color(dots.color);
    let half = size.width.min(size.height) / 2.0;
    let places = |end: f32| {
        (0_u16..)
            .map(|index| f32::from(index) * dots.dot)
            .take_while(move |place| *place < end)
    };
    for (y, levels) in places(size.height).zip(LEVELS.iter().cycle()) {
        // Dots next to each other are one rectangle: there are many of them.
        let mut start: Option<f32> = None;
        let mut row = |from: f32, to: f32| {
            let line = Rect::from_origin_size(Offset::new(from, y), Size::new(to - from, dots.dot));
            canvas.draw_rect(line, &paint);
        };
        for (x, level) in places(size.width).zip(levels.iter().cycle()) {
            let (across, down) = (
                2.0f32.mul_add(x, -size.width) / 2.0 / half,
                2.0f32.mul_add(y, -size.height) / 2.0 / half,
            );
            let shown = light(dots.pattern, dots.phase, across, down) * 16.0 > *level + 0.5;
            match (shown, start) {
                (true, None) => start = Some(x),
                (false, Some(from)) => {
                    row(from, x);
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(from) = start {
            row(from, size.width);
        }
    }
}

impl From<Dither> for Widget {
    fn from(value: Dither) -> Self {
        Builder::new(move |context| {
            let color = value
                .color
                .unwrap_or_else(|| Theme::of(context).muted_foreground);
            Looping::new(value.period, move |phase| {
                let dots = Dots {
                    phase,
                    pattern: value.pattern,
                    dot: value.dot,
                    color,
                };
                ClipRect::new(filling(dots, draw)).into()
            })
            .into()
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
