# Sky

Pictures of the weather.

```sh
cargo incular add wigggle/sky
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## ui/wigggle/sky.rs

```rust
//! Pictures of the weather.

use super::super::{
    drawing::{drawing, stroke},
    theme::{Theme, hex, mix},
};
use incular::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    /// For assistive technology.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::PartlyCloudy => "Partly cloudy",
            Self::Cloudy => "Cloudy",
            Self::Rain => "Rain",
            Self::Snow => "Snow",
            Self::Storm => "Thunderstorm",
        }
    }

    #[must_use]
    pub fn picture(self, theme: &Theme, size: f32) -> Widget {
        let picture = Picture {
            sky: self,
            cloud: mix(theme.card, theme.muted_foreground, 60),
        };
        drawing(Size::new(size, size), picture, draw)
    }
}

#[derive(PartialEq)]
struct Picture {
    sky: Sky,
    cloud: Color,
}

const SUN: Color = hex(0xf5_9e_0b);
const WATER: Color = hex(0x3b_82_f6);

/// Draws in a box of 24 by 24, scaled to `size`.
fn draw(picture: &Picture, canvas: &mut Canvas, size: Size) {
    let unit = size.width / 24.0;
    let at = |x: f32, y: f32| Offset::new(x * unit, y * unit);
    let fill = |color: Color| Paint::new().color(color);
    let sun = |canvas: &mut Canvas, x: f32, y: f32, radius: f32| {
        canvas.draw_circle(at(x, y), radius * unit, &fill(SUN));
        for ray in 0..8_u8 {
            let (sin, cos) = (f32::from(ray) / 8.0 * TAU).sin_cos();
            let reach = |far: f32| at(far.mul_add(cos, x), far.mul_add(sin, y));
            canvas.draw_line(
                reach(radius + 2.0),
                reach(radius + 3.6),
                &stroke(SUN, 1.6 * unit),
            );
        }
    };
    let cloud = |canvas: &mut Canvas, y: f32| {
        let paint = fill(picture.cloud);
        for (x, up, radius) in [(7.0, 0.0, 4.0), (12.0, 3.0, 5.4), (17.4, -0.4, 3.6)] {
            canvas.draw_circle(at(x, y - up), radius * unit, &paint);
        }
        let base = Rect::from_origin_size(at(7.0, y - 2.0), Size::new(10.4 * unit, 6.0 * unit));
        canvas.draw_rect(base, &paint);
    };
    match picture.sky {
        Sky::Clear => sun(canvas, 12.0, 12.0, 5.0),
        Sky::PartlyCloudy => {
            sun(canvas, 16.0, 8.0, 3.6);
            cloud(canvas, 16.0);
        }
        Sky::Cloudy => cloud(canvas, 14.0),
        Sky::Rain => {
            cloud(canvas, 11.0);
            for x in [8.0, 12.5, 17.0] {
                canvas.draw_line(at(x, 17.5), at(x - 1.6, 21.5), &stroke(WATER, 1.6 * unit));
            }
        }
        Sky::Snow => {
            cloud(canvas, 11.0);
            for (x, y) in [(7.5, 18.5), (12.0, 21.0), (16.5, 18.5)] {
                canvas.draw_circle(at(x, y), 1.2 * unit, &fill(WATER));
            }
        }
        Sky::Storm => {
            cloud(canvas, 11.0);
            let bolt = [(13.0, 14.0), (10.5, 18.5), (13.5, 18.5), (11.0, 23.0)];
            for points in bolt.windows(2) {
                if let [from, to] = points {
                    canvas.draw_line(at(from.0, from.1), at(to.0, to.1), &stroke(SUN, 1.8 * unit));
                }
            }
        }
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
