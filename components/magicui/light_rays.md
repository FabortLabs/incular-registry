# Light rays

Rays of light that fall from above.

```sh
cargo incular add magicui/light_rays
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::light_rays::LightRays;
use incular::prelude::*;

pub fn preview() -> Widget {
    LightRays::new().into()
}
```

## Examples

### Warm

```rust
use crate::ui::{magicui::light_rays::LightRays, theme::hex};
use incular::prelude::*;

pub fn warm() -> Widget {
    LightRays::new()
        .count(4)
        .color(hex(0xf9_73_15))
        .reach(1.1)
        .into()
}
```

## ui/magicui/light_rays.rs

```rust
//! Rays of light that fall from above.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::Looping,
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    widgets::ImageFiltered,
};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct LightRays {
    count: u16,
    color: Color,
    blur: f32,
    period: Duration,
    reach: f32,
}

impl Default for LightRays {
    fn default() -> Self {
        Self::new()
    }
}

impl LightRays {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 7,
            color: hex(0x60_a5_fa),
            blur: 14.0,
            period: Duration::from_secs(14),
            reach: 0.9,
        }
    }

    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// How soft the edges are.
    #[must_use]
    pub const fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// How long the rays take to sway there and back.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// How far down the rays go, as a part of the height.
    #[must_use]
    pub const fn reach(mut self, part: f32) -> Self {
        self.reach = part;
        self
    }
}

#[derive(PartialEq)]
struct Rays {
    phase: f32,
    count: u16,
    color: Color,
    reach: f32,
}

fn draw(rays: &Rays, canvas: &mut Canvas, size: Size) {
    let length = size.height * rays.reach;
    for index in 0..rays.count {
        let part = |seed: u16| scatter(index ^ seed);
        let wave = |seed: u16| (rays.phase + part(seed)).mul_add(TAU, 0.0).sin();
        let start = (f32::from(index) + part(0x11)) / f32::from(rays.count.max(1)) * size.width;
        let lean = wave(0x22).mul_add(0.12, part(0x33).mul_add(0.5, -0.25));
        let width = part(0x44).mul_add(0.08, 0.04) * size.width;
        let light = f32::midpoint(wave(0x55), 1.0).mul_add(0.35, 0.15);
        let end = lean.mul_add(length, start);
        let mut ray = Path::builder();
        ray.move_to(Offset::new(start - width / 4.0, -20.0));
        ray.line_to(Offset::new(start + width / 4.0, -20.0));
        ray.line_to(Offset::new(end + width, length));
        ray.line_to(Offset::new(end - width, length));
        ray.close();
        let stops = GradientStops::even(&[fade(rays.color, light), fade(rays.color, 0.0)]);
        let (from, to) = (Offset::new(start, 0.0), Offset::new(end, length));
        let paint = Paint::new().brush(LinearGradient::new(from, to, stops));
        canvas.draw_path(Arc::new(ray.build()), &paint, FillRule::NonZero);
    }
}

impl From<LightRays> for Widget {
    fn from(value: LightRays) -> Self {
        let swaying = Looping::new(value.period, move |phase| {
            let rays = Rays {
                phase,
                count: value.count,
                color: value.color,
                reach: value.reach,
            };
            ImageFiltered::blur(value.blur, filling(rays, draw)).into()
        });
        ClipRect::new(swaying).into()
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
