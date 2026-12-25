# Flickering grid

A grid of small squares that flicker.

```sh
cargo incular add magicui/flickering_grid
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::flickering_grid::FlickeringGrid;
use incular::prelude::*;

pub fn preview() -> Widget {
    FlickeringGrid::new().into()
}
```

## Examples

### Colour

```rust
use crate::ui::{magicui::flickering_grid::FlickeringGrid, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    FlickeringGrid::new()
        .squares(10.0, 4.0)
        .color(hex(0x60_a5_fa))
        .brightest(0.9)
        .into()
}
```

## ui/magicui/flickering_grid.rs

```rust
//! A grid of small squares that flicker.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct FlickeringGrid {
    square: f32,
    gap: f32,
    color: Option<Color>,
    brightest: f32,
}

impl Default for FlickeringGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl FlickeringGrid {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            square: 4.0,
            gap: 6.0,
            color: None,
            brightest: 0.4,
        }
    }

    /// The size of a square and the space after it, at least 2 each.
    #[must_use]
    pub const fn squares(mut self, size: f32, gap: f32) -> Self {
        self.square = size.max(2.0);
        self.gap = gap.max(2.0);
        self
    }

    /// The default is the colour of quiet text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How opaque a square is at its brightest, from 0 to 1.
    #[must_use]
    pub const fn brightest(mut self, opacity: f32) -> Self {
        self.brightest = opacity;
        self
    }
}

#[derive(PartialEq)]
struct Squares {
    phase: f32,
    size: f32,
    step: f32,
    color: Color,
    brightest: f32,
}

fn draw(grid: &Squares, canvas: &mut Canvas, size: Size) {
    let places = |end: f32| {
        (0_u16..)
            .map(|index| f32::from(index) * grid.step)
            .take_while(move |place| *place < end)
    };
    let squares = places(size.height).flat_map(|y| places(size.width).map(move |x| (x, y)));
    for ((x, y), seed) in squares.zip((0_u16..=u16::MAX).cycle()) {
        // A whole number of flickers, so the loop has no seam.
        let flickers = scatter(seed).mul_add(4.0, 1.0).floor();
        let wave = (phase_of(grid.phase, flickers, seed) * TAU).sin();
        let light = scatter(seed ^ 0x3131) * f32::midpoint(wave, 1.0);
        let square = Rect::from_origin_size(Offset::new(x, y), Size::new(grid.size, grid.size));
        let paint = Paint::new().color(fade(grid.color, light * grid.brightest));
        canvas.draw_rect(square, &paint);
    }
}

fn phase_of(phase: f32, rounds: f32, seed: u16) -> f32 {
    phase.mul_add(rounds, scatter(seed ^ 0x5555))
}

impl From<FlickeringGrid> for Widget {
    fn from(value: FlickeringGrid) -> Self {
        Builder::new(move |context| {
            let color = value
                .color
                .unwrap_or_else(|| Theme::of(context).muted_foreground);
            Looping::new(Duration::from_secs(8), move |phase| {
                let squares = Squares {
                    phase,
                    size: value.square,
                    step: value.square + value.gap,
                    color,
                    brightest: value.brightest,
                };
                ClipRect::new(filling(squares, draw)).into()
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
