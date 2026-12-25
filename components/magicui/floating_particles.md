# Floating particles

A cloud of specks in space that turns and rises.

```sh
cargo incular add magicui/floating_particles
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::floating_particles::FloatingParticles;
use incular::prelude::*;

pub fn preview() -> Widget {
    FloatingParticles::new().into()
}
```

## ui/magicui/floating_particles.rs

```rust
//! A cloud of specks in space that turns and rises.

use super::super::{
    drawing::{center, fade, filling, scatter},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    time::Duration,
};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct FloatingParticles {
    count: u16,
    color: Option<Color>,
    period: Duration,
}

impl Default for FloatingParticles {
    fn default() -> Self {
        Self::new()
    }
}

impl FloatingParticles {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 220,
            color: None,
            period: Duration::from_secs(40),
        }
    }

    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    /// The default is the colour of text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How long one turn takes.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Cloud {
    phase: f32,
    count: u16,
    color: Color,
}

fn draw(cloud: &Cloud, canvas: &mut Canvas, size: Size) {
    /// From the eye to the middle of the cloud, whose radius is 1.
    const EYE: f32 = 2.2;
    let middle = center(size);
    let reach = size.width.max(size.height) * 0.9;
    for index in 0..cloud.count {
        let part = |seed: u16| scatter(index ^ seed);
        // Whole numbers of turns and climbs, so the loop has no seam.
        let climbs = part(0x1b).mul_add(2.0, 1.0).floor();
        let height = cloud.phase.mul_add(climbs, part(0x2c)).rem_euclid(1.0);
        let (sin, cos) = ((cloud.phase + part(0x3d)) * TAU).sin_cos();
        let out = part(0x4e).sqrt();
        let near = out.mul_add(-sin, EYE).recip();
        let at = Offset::new(
            (out * cos * near).mul_add(reach, middle.x),
            (height.mul_add(-2.0, 1.0) * near).mul_add(reach, middle.y),
        );
        // Closer ones are larger and brighter; none pops up at an edge.
        let light = (height * PI).sin() * near.mul_add(1.1, -0.25);
        canvas.draw_circle(
            at,
            near * 3.0,
            &Paint::new().color(fade(cloud.color, light)),
        );
    }
}

impl From<FloatingParticles> for Widget {
    fn from(value: FloatingParticles) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            Looping::new(value.period, move |phase| {
                let cloud = Cloud {
                    phase,
                    count: value.count,
                    color,
                };
                ClipRect::new(filling(cloud, draw)).into()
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
