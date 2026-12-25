# Caustics background

Light on the floor of a pool, which moves with the water.

```sh
cargo incular add kokonutui/caustics_background
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pointer, theme

## Usage

```rust
use crate::ui::{kokonutui::caustics_background::CausticsBackground, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title = Text::new("Deep end").style(Theme::title(Color::WHITE).font_size(36.0));
    SizedBox::new()
        .width(432.0)
        .height(260.0)
        .child(CausticsBackground::new(title))
        .into()
}
```

## ui/kokonutui/caustics_background.rs

```rust
//! Light on the floor of a pool, which moves with the water.

use super::super::{
    drawing::{fade, filling},
    letters::position,
    motion::Looping,
    pointer::following,
    theme::hex,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{sync::Arc, time::Duration};

/// The pointer makes waves. It fills its parent, which must be bounded.
#[derive(Clone)]
pub struct CausticsBackground {
    child: Widget,
    water: Color,
}

impl CausticsBackground {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            water: hex(0x0007_7fa8),
        }
    }

    /// The colour of the floor under the water.
    #[must_use]
    pub const fn water(mut self, water: Color) -> Self {
        self.water = water;
        self
    }
}

#[derive(PartialEq)]
struct Light {
    /// From 0 to 1, and there as at 0 again.
    time: f32,
    pointer: Option<Offset>,
}

const TILE: f32 = 8.0;
/// How many strengths of light there are.
const LEVELS: u8 = 12;

/// Where the light that enters the water at a place reaches the floor.
fn bent(light: &Light, x: f32, y: f32) -> Offset {
    let turn = light.time * std::f32::consts::TAU;
    // The slopes of waves in some directions, each a whole number of rounds.
    let waves: [(f32, f32, f32, f32); 5] = [
        (0.045, 0.021, 3.0, 8.0),
        (-0.031, 0.047, 4.0, 7.5),
        (0.012, -0.062, 5.0, 5.5),
        (0.071, 0.038, 7.0, 3.6),
        (-0.066, -0.055, 6.0, 3.2),
    ];
    let mut at = Offset::new(x, y);
    for (across, down, rounds, deep) in waves {
        let slope = (rounds.mul_add(turn, y.mul_add(down, x * across))).cos() * deep;
        let long = f32::hypot(across, down);
        at.x += slope * across / long;
        at.y += slope * down / long;
    }
    if let Some(pointer) = light.pointer {
        let (dx, dy) = (x - pointer.x, y - pointer.y);
        let far = dx.hypot(dy).max(1.0);
        let ring = turn.mul_add(-40.0, far * 0.12).sin() * 9.0 * (-far / 60.0).exp();
        at.x += ring * dx / far;
        at.y += ring * dy / far;
    }
    at
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    let count = |length: f32| (0..).take_while(move |n| position(*n) * TILE < length + 60.0);
    let across = count(size.width).count();
    let grid: Vec<Vec<Offset>> = count(size.height)
        .map(|row| {
            let y = position(row).mul_add(TILE, -24.0);
            (0..across)
                .map(|column| bent(light, position(column).mul_add(TILE, -24.0), y))
                .collect()
        })
        .collect();
    // All that is equally bright is drawn at once.
    let mut levels: Vec<PathBuilder> = (0..LEVELS).map(|_| Path::builder()).collect();
    for rows in grid.windows(2) {
        for column in 1..across {
            let corners = [
                rows[0][column - 1],
                rows[0][column],
                rows[1][column],
                rows[1][column - 1],
            ];
            let (one, two) = (corners[2] - corners[0], corners[3] - corners[1]);
            let area = one.x.mul_add(two.y, -one.y * two.x).abs() / 2.0;
            // The same light on less of the floor is brighter.
            let bright = (TILE * TILE / area.max(TILE) - 0.9) * 0.3;
            let level = (0..LEVELS).rev().find(|level| bright >= strength(*level));
            if let Some(path) = level.and_then(|level| levels.get_mut(usize::from(level))) {
                path.add_polygon(&corners, true);
            }
        }
    }
    for (level, path) in (0..LEVELS).zip(levels) {
        let paint = Paint::new().color(fade(hex(0x00e6_fdff), strength(level)));
        canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
    }
}

fn strength(level: u8) -> f32 {
    (f32::from(level) + 0.5) / f32::from(LEVELS) * 0.8
}

impl From<CausticsBackground> for Widget {
    fn from(value: CausticsBackground) -> Self {
        following(move |pointer| {
            let light = Looping::new(Duration::from_secs(40), move |time| {
                filling(Light { time, pointer }, draw)
            });
            let layers = [
                Self::from(Positioned::fill(Container::new().color(value.water))),
                Positioned::fill(IgnorePointer::new(ClipRect::new(light))).into(),
                Positioned::fill(Center::new(value.child.clone())).into(),
            ];
            Stack::new(layers).into()
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
