# Warp background

A box seen from its open end, with beams that race into it.

```sh
cargo incular add magicui/warp_background
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{card::Card, magicui::warp_background::WarpBackground};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Ready to jump")
        .description("The way ahead is clear.");
    WarpBackground::new(SizedBox::new().width(240.0).child(card)).into()
}
```

## Examples

### Many beams

```rust
use crate::ui::{card::Card, magicui::warp_background::WarpBackground, theme::hex};
use incular::prelude::*;

pub fn many() -> Widget {
    let card = Card::new()
        .title("Busy road")
        .description("Everyone goes home.");
    WarpBackground::new(SizedBox::new().width(240.0).child(card))
        .beams(32)
        .depth(80.0)
        .colors(hex(0xf5_9e_0b), hex(0xef_44_44))
        .into()
}
```

## ui/magicui/warp_background.rs

```rust
//! A box seen from its open end, with beams that race into it.

use super::super::{
    drawing::{behind, fade, scatter, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct WarpBackground {
    child: Widget,
    depth: f32,
    beams: u16,
    colors: [Color; 2],
    period: Duration,
}

impl WarpBackground {
    /// `child` is at the far end, usually a card.
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            depth: 72.0,
            beams: 12,
            colors: [hex(0x8b_5c_f6), hex(0x06_b6_d4)],
            period: Duration::from_secs(12),
        }
    }

    /// The width of the walls around the child.
    #[must_use]
    pub fn depth(mut self, depth: f32) -> Self {
        self.depth = depth;
        self
    }

    /// How many beams there are, on all sides together.
    #[must_use]
    pub fn beams(mut self, count: u16) -> Self {
        self.beams = count;
        self
    }

    /// Every beam has a colour between these.
    #[must_use]
    pub fn colors(mut self, first: Color, last: Color) -> Self {
        self.colors = [first, last];
        self
    }
}

#[derive(PartialEq)]
struct Walls {
    phase: f32,
    depth: f32,
    beams: u16,
    colors: [Color; 2],
    line: Color,
}

/// How many lanes a wall has.
const LANES: u8 = 8;

fn draw(walls: &Walls, canvas: &mut Canvas, size: Size) {
    /// Cross lines, which get closer together further in.
    const RINGS: u8 = 7;
    let line = stroke(walls.line, 1.0);
    // `far` is 0 at the open end and 1 at the child.
    let ring = |far: f32| {
        let inset = walls.depth * far;
        let [right, bottom] = [size.width - inset, size.height - inset];
        [
            Offset::new(inset, inset),
            Offset::new(right, inset),
            Offset::new(right, bottom),
            Offset::new(inset, bottom),
        ]
    };
    // Things that move steadily away get slower on the screen.
    let far = |depth: f32| depth * 3.0 / depth.mul_add(2.0, 1.0);
    let point = |wall: usize, along: f32, far: f32| {
        let corners = ring(far);
        corners[wall % 4].lerp(&corners[(wall + 1) % 4], along)
    };
    for wall in 0..4 {
        for lane in 0..LANES {
            let along = f32::from(lane) / f32::from(LANES);
            canvas.draw_line(point(wall, along, 0.0), point(wall, along, 1.0), &line);
        }
        for index in 0..=RINGS {
            let depth = far(f32::from(index) / f32::from(RINGS));
            canvas.draw_line(point(wall, 0.0, depth), point(wall, 1.0, depth), &line);
        }
    }
    for (index, wall) in (0..walls.beams).zip((0_usize..4).cycle()) {
        // Whole numbers of trips, so the loop has no seam.
        let trips = scatter(index).mul_add(3.0, 2.0).floor();
        let head = walls
            .phase
            .mul_add(trips, scatter(index ^ 0x77))
            .rem_euclid(1.0)
            * 1.3;
        let [from, to] = [head - 0.3, head].map(|depth| far(depth.clamp(0.0, 1.0)));
        if to <= from {
            continue;
        }
        let lane = (scatter(index ^ 0x3c) * f32::from(LANES)).floor();
        let [left, right] = [lane, lane + 1.0].map(|lane| lane / f32::from(LANES));
        let color = walls.colors[0].lerp_unclamped(walls.colors[1], scatter(index ^ 0x99));
        let mut beam = Path::builder();
        beam.move_to(point(wall, left, from));
        beam.line_to(point(wall, right, from));
        beam.line_to(point(wall, right, to));
        beam.line_to(point(wall, left, to));
        beam.close();
        let middle = f32::midpoint(left, right);
        let stops = GradientStops::even(&[fade(color, 0.0), color]);
        let light = LinearGradient::new(point(wall, middle, from), point(wall, middle, to), stops);
        let paint = Paint::new().brush(light);
        canvas.draw_path(Arc::new(beam.build()), &paint, FillRule::NonZero);
    }
}

impl From<WarpBackground> for Widget {
    fn from(value: WarpBackground) -> Self {
        Builder::new(move |context| {
            let line = Theme::of(context).border;
            let content: Self =
                Padding::new(EdgeInsets::all(value.depth), value.child.clone()).into();
            let value = value.clone();
            Looping::new(value.period, move |phase| {
                let walls = Walls {
                    phase,
                    depth: value.depth,
                    beams: value.beams,
                    colors: value.colors,
                    line,
                };
                behind(content.clone(), walls, draw)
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
