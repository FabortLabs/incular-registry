# Radar terrain

Lines of equal height over hills that move, with a light that sweeps up.

```sh
cargo incular add smoothui/radar_terrain
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::{smoothui::radar_terrain::RadarTerrain, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title = Text::new("Sector 7").style(
        Theme::label(Color::WHITE)
            .font_size(28.0)
            .line_height(Some(1.2)),
    );
    RadarTerrain::new(title).into()
}
```

## ui/smoothui/radar_terrain.rs

```rust
//! Lines of equal height over hills that move, with a light that sweeps up.

use super::super::{
    drawing::{fade, filling, stroke},
    letters::position,
    motion::Looping,
    theme::hex,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{f32::consts::TAU, time::Duration};

/// How far apart the heights are measured.
const TILE: f32 = 12.0;

/// It fills its parent, which must be bounded.
#[derive(Clone)]
pub struct RadarTerrain {
    child: Widget,
    lines: u8,
}

impl RadarTerrain {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            lines: 14,
        }
    }

    /// How many heights have a line. Defaults to 14.
    #[must_use]
    pub const fn lines(mut self, lines: u8) -> Self {
        self.lines = lines;
        self
    }
}

/// From 0 to 1. The same at 1 as at a `phase` of 0.
fn height(x: f32, y: f32, phase: f32) -> f32 {
    let turn = phase * TAU;
    let waves = [
        (0.009, 0.006, 1.0, 0.30),
        (-0.013, 0.011, -1.0, 0.26),
        (0.019, -0.016, 2.0, 0.18),
        (0.007, 0.028, -2.0, 0.14),
        (-0.034, -0.012, 1.0, 0.08),
    ];
    let sum: f32 = waves
        .iter()
        .map(|&(across, down, rounds, high)| {
            x.mul_add(across, y.mul_add(down, turn * rounds)).sin() * high
        })
        .sum();
    sum.mul_add(0.5, 0.5).clamp(0.0, 1.0)
}

/// Where a line at `level` crosses the edges of a tile, two by two.
fn crossings(corners: [(Offset, f32); 4], level: f32) -> impl Iterator<Item = Offset> {
    (0..4).filter_map(move |side| {
        let (from, low) = corners[side];
        let (to, high) = corners[(side + 1) % 4];
        if (low < level) == (high < level) {
            return None;
        }
        let share = (level - low) / (high - low);
        Some(Offset::new(
            (to.x - from.x).mul_add(share, from.x),
            (to.y - from.y).mul_add(share, from.y),
        ))
    })
}

fn draw(phase: f32, lines: u8, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(all, &Paint::new().color(hex(0x02_0f_0d)));
    let count = |length: f32| {
        (0..400)
            .take_while(|n| position(*n) * TILE < length + TILE)
            .count()
    };
    let (across, down) = (count(size.width), count(size.height));
    let at = |x: usize, y: usize| Offset::new(position(x) * TILE, position(y) * TILE);
    let heights: Vec<Vec<f32>> = (0..down)
        .map(|y| {
            let row = (0..across).map(|x| at(x, y));
            row.map(|at| height(at.x, at.y, phase)).collect()
        })
        .collect();
    let sweep = (phase * TAU * 2.0).sin().mul_add(0.32, 0.5);
    for line in 1..=lines {
        let level = f32::from(line) / f32::from(lines + 1);
        let mut path = PathBuilder::default();
        for y in 1..down {
            for x in 1..across {
                let corner = |x: usize, y: usize| (at(x, y), heights[y][x]);
                let corners = [
                    corner(x - 1, y - 1),
                    corner(x, y - 1),
                    corner(x, y),
                    corner(x - 1, y),
                ];
                let mut ends = crossings(corners, level);
                while let (Some(from), Some(to)) = (ends.next(), ends.next()) {
                    path.move_to(from).line_to(to);
                }
            }
        }
        let light = (-(level - sweep).abs() * 14.0).exp();
        let color = hex(if light > 0.35 { 0xbe_f2_65 } else { 0x34_d3_99 });
        let paint = stroke(
            fade(color, light.mul_add(0.6, level.mul_add(0.3, 0.2))),
            light + 1.0,
        );
        canvas.draw_path(path.build().into(), &paint, FillRule::NonZero);
    }
}

impl From<RadarTerrain> for Widget {
    fn from(value: RadarTerrain) -> Self {
        let lines = value.lines;
        let hills = Looping::new(Duration::from_secs(40), move |phase| {
            filling((phase, lines), |&(phase, lines), canvas, size| {
                draw(phase, lines, canvas, size);
            })
        });
        Stack::new([
            Self::from(Positioned::fill(hills)),
            Center::new(value.child).into(),
        ])
        .into()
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
