# Lunar transit

A moon in front of the sun, for behind a title.

```sh
cargo incular add smoothui/lunar_transit
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{smoothui::lunar_transit::LunarTransit, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title =
        Text::new("Totality").style(Theme::label(Color::rgba(230, 221, 255, 255)).font_size(20.0));
    LunarTransit::new(title).into()
}
```

## ui/smoothui/lunar_transit.rs

```rust
//! A moon in front of the sun, for behind a title.

use super::super::{
    drawing::{center, fade, filling, scatter},
    motion::Looping,
    pointer::leaning,
    theme::hex,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// The moon moves a little with the pointer. It fills its parent, which must
/// be bounded.
#[derive(Clone)]
pub struct LunarTransit {
    child: Widget,
    corona: f32,
}

impl LunarTransit {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            corona: 1.0,
        }
    }

    /// How strong the light around the moon is. Defaults to 1.
    #[must_use]
    pub const fn corona(mut self, corona: f32) -> Self {
        self.corona = corona.clamp(0.25, 1.75);
        self
    }
}

#[derive(PartialEq)]
struct Sky {
    phase: f32,
    lean: Offset,
    corona: f32,
}

fn draw(sky: &Sky, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(all, &Paint::new().color(hex(0x05_05_0f)));
    for star in 0..90_u16 {
        let at = |seed: u16| scatter(star * 3 + seed);
        let place = Offset::new(at(0) * size.width, at(1) * size.height);
        let twinkle = (sky.phase.mul_add(TAU, at(2) * TAU))
            .sin()
            .mul_add(0.15, 0.4);
        canvas.draw_circle(
            place,
            at(2) + 0.3,
            &Paint::new().color(fade(Color::WHITE, twinkle)),
        );
    }
    let side = size.width.min(size.height);
    let radius = side * 0.264;
    let middle = center(size) + Offset::new(sky.lean.x * side * 0.08, sky.lean.y * side * 0.08);
    // Rays of different lengths, which turn slowly and never jump.
    for ray in 0..72_u16 {
        let angle = f32::from(ray) / 72.0 * TAU;
        let wave = |rounds: f32, times: f32, start: f32| {
            sky.phase
                .mul_add(TAU * times, angle.mul_add(rounds, start))
                .sin()
        };
        let long = wave(3.0, 1.0, 0.0).mul_add(0.24, wave(7.0, -1.0, 2.0).mul_add(0.16, 0.62));
        let at = middle + Offset::new(angle.cos() * radius, angle.sin() * radius);
        let reach = radius * long * 0.95;
        let color = hex(0x8b_6b_ec);
        let glow = [
            fade(color, 0.2 * sky.corona * long),
            fade(color, 0.05 * sky.corona * long),
            fade(color, 0.0),
        ];
        let glow = RadialGradient::new(at, reach.max(1.0), GradientStops::even(&glow));
        canvas.draw_circle(at, reach, &Paint::new().shader(glow));
    }
    for (width, light) in [(7.0, 0.12), (3.5, 0.3), (1.5, 0.95)] {
        let rim = Paint::new()
            .color(fade(hex(0xe6_dd_ff), light))
            .style(PaintStyle::Stroke)
            .stroke_width(width);
        canvas.draw_circle(middle, radius, &rim);
    }
    let shift = Offset::new((sky.phase * TAU).sin() * 0.07 * side, -0.06 * side);
    let moon = Paint::new().color(hex(0x06_05_0d));
    canvas.draw_circle(middle, radius - 0.5, &moon);
    let shade = [fade(hex(0x2a_24_45), 0.6), fade(hex(0x06_05_0d), 0.0)];
    let shade = RadialGradient::new(middle + shift, radius * 0.9, GradientStops::even(&shade));
    canvas.draw_circle(middle, radius - 1.0, &Paint::new().shader(shade));
}

impl From<LunarTransit> for Widget {
    fn from(value: LunarTransit) -> Self {
        leaning(move |pointed| {
            let lean = pointed.map_or(Offset::ZERO, |pointed| pointed.share());
            let corona = value.corona;
            let sky = Looping::new(Duration::from_secs(24), move |phase| {
                let sky = Sky {
                    phase,
                    lean,
                    corona,
                };
                filling(sky, draw)
            });
            Stack::new([
                Self::from(Positioned::fill(sky)),
                Center::new(value.child.clone()).into(),
            ])
            .into()
        })
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
