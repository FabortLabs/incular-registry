# Ripple

Rings that breathe behind a centrepiece.

```sh
cargo incular add magicui/ripple
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{magicui::ripple::Ripple, theme::Theme};
use incular::{config::StackFit, prelude::*};

pub fn preview() -> Widget {
    let title = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground);
        Center::new(Text::new("Listening…").style(style)).into()
    });
    Stack::new([
        Widget::from(Ripple::new().diameter(110.0).step(50.0)),
        title.into(),
    ])
    .fit(StackFit::Expand)
    .into()
}
```

## ui/magicui/ripple.rs

```rust
//! Rings that breathe behind a centrepiece.

use super::super::{
    drawing::{center, fade, filling, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    diameter: f32,
    step: f32,
    opacity: f32,
    rings: u8,
}

impl Default for Ripple {
    fn default() -> Self {
        Self::new()
    }
}

impl Ripple {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            diameter: 210.0,
            step: 70.0,
            opacity: 0.24,
            rings: 8,
        }
    }

    /// The diameter of the innermost ring.
    #[must_use]
    pub const fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// How much wider each ring is than the one inside it.
    #[must_use]
    pub const fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// The opacity of the innermost ring; each one out is fainter.
    #[must_use]
    pub const fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    #[must_use]
    pub const fn rings(mut self, rings: u8) -> Self {
        self.rings = rings;
        self
    }
}

#[derive(PartialEq)]
struct Rings {
    phase: f32,
    diameter: f32,
    step: f32,
    opacity: f32,
    count: u8,
    color: Color,
}

fn draw(rings: &Rings, canvas: &mut Canvas, size: Size) {
    for index in 0..rings.count {
        let index = f32::from(index);
        let opacity = index.mul_add(-0.03, rings.opacity);
        if opacity <= 0.0 {
            break;
        }
        // Every ring follows the one inside it a little later.
        let wave = (index.mul_add(-0.03, rings.phase) * TAU).cos();
        let scale = wave.mul_add(0.05, 0.95);
        let radius = index.mul_add(rings.step, rings.diameter) / 2.0 * scale;
        let center = center(size);
        let fill = Paint::new().color(fade(rings.color, opacity / 4.0));
        canvas.draw_circle(center, radius, &fill);
        canvas.draw_circle(center, radius, &stroke(fade(rings.color, opacity), 1.0));
    }
}

impl From<Ripple> for Widget {
    fn from(value: Ripple) -> Self {
        Builder::new(move |context| {
            let color = Theme::of(context).foreground;
            Looping::new(Duration::from_secs(2), move |phase| {
                let rings = Rings {
                    phase,
                    diameter: value.diameter,
                    step: value.step,
                    opacity: value.opacity,
                    count: value.rings,
                    color,
                };
                ClipRect::new(filling(rings, draw)).into()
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
