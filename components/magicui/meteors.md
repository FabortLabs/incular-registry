# Meteors

Meteors that streak across a background.

```sh
cargo incular add magicui/meteors
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{magicui::meteors::Meteors, theme::Theme};
use incular::{config::StackFit, prelude::*};

pub fn preview() -> Widget {
    let title = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(28.0);
        Center::new(Text::new("Meteors").style(style)).into()
    });
    Stack::new([Widget::from(Meteors::new().count(30)), title.into()])
        .fit(StackFit::Expand)
        .into()
}
```

## ui/magicui/meteors.rs

```rust
//! Meteors that streak across a background.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::Looping,
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct Meteors {
    count: u16,
    angle: f32,
    period: Duration,
}

impl Default for Meteors {
    fn default() -> Self {
        Self::new()
    }
}

impl Meteors {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 20,
            angle: 35.0,
            period: Duration::from_secs(10),
        }
    }

    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    /// How far they fall below the horizontal, in degrees, towards the left.
    #[must_use]
    pub const fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// How long the slowest one takes. The fastest is five times as fast.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Shower {
    phase: f32,
    count: u16,
    angle: f32,
    color: Color,
}

fn draw(shower: &Shower, canvas: &mut Canvas, size: Size) {
    const TAIL: f32 = 50.0;
    let (sin, cos) = shower.angle.to_radians().sin_cos();
    // Far enough to leave the box on either side.
    let distance = (size.height / sin.max(0.1)).min(size.width / cos.max(0.1)) + TAIL;
    for index in 0..shower.count {
        let laps = scatter(index).mul_add(5.0, 1.0).floor();
        let progress = shower
            .phase
            .mul_add(laps, scatter(index ^ 0x2a2a))
            .rem_euclid(1.0);
        let start = scatter(index ^ 0x1111) * size.height.mul_add(cos / sin.max(0.1), size.width);
        let head = Offset::new(
            cos.mul_add(-progress * distance, start),
            sin * progress * distance,
        );
        let tail = Offset::new(cos.mul_add(TAIL, head.x), sin.mul_add(-TAIL, head.y));
        // The last third of the way, it burns out.
        let color = fade(shower.color, ((1.0 - progress) / 0.3).min(1.0));
        let stops = GradientStops::new(vec![
            GradientStop { offset: 0.0, color },
            GradientStop {
                offset: 1.0,
                color: fade(color, 0.0),
            },
        ]);
        let trail = Paint::new()
            .brush(LinearGradient::new(head, tail, stops))
            .stroke()
            .stroke_width(1.0);
        canvas.draw_line(head, tail, &trail);
        canvas.draw_circle(head, 1.5, &Paint::new().color(color));
    }
}

impl From<Meteors> for Widget {
    fn from(value: Meteors) -> Self {
        Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            Looping::new(value.period, move |phase| {
                let shower = Shower {
                    phase,
                    count: value.count,
                    angle: value.angle,
                    color,
                };
                ClipRect::new(filling(shower, draw)).into()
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
