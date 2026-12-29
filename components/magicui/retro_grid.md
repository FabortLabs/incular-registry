# Retro grid

A floor of lines that rolls towards you, as in old video games.

```sh
cargo incular add magicui/retro_grid
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::retro_grid::RetroGrid;
use incular::prelude::*;

pub fn preview() -> Widget {
    RetroGrid::new().into()
}
```

## Examples

### Sunset

```rust
use crate::ui::{magicui::retro_grid::RetroGrid, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn sunset() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 300.0),
        GradientStops::even(&[hex(0x1e_1b_4b), hex(0x9d_17_4d)]),
    );
    let floor = RetroGrid::new()
        .horizon(0.5)
        .cell(80.0)
        .color(hex(0xf4_72_b6));
    Container::new().background(sky).child(floor).into()
}
```

## ui/magicui/retro_grid.rs

```rust
//! A floor of lines that rolls towards you, as in old video games.

use super::super::{
    drawing::{fade, filling, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct RetroGrid {
    horizon: f32,
    cell: f32,
    color: Option<Color>,
    period: Duration,
}

impl Default for RetroGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl RetroGrid {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            horizon: 0.35,
            cell: 60.0,
            color: None,
            period: Duration::from_millis(1500),
        }
    }

    /// How far down the horizon is, from 0 to 1.
    #[must_use]
    pub const fn horizon(mut self, part: f32) -> Self {
        self.horizon = part;
        self
    }

    /// The width of a cell at the lower edge, at least 8.
    #[must_use]
    pub const fn cell(mut self, width: f32) -> Self {
        self.cell = width.max(8.0);
        self
    }

    /// The default is the colour of quiet text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How long a line takes to reach the place of the one before it.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Floor {
    phase: f32,
    horizon: f32,
    cell: f32,
    color: Color,
}

fn draw(floor: &Floor, canvas: &mut Canvas, size: Size) {
    /// How many lines lie across the floor.
    const LINES: u8 = 24;
    /// The parts a line towards the horizon is drawn in, to fade.
    const PARTS: u8 = 12;
    let top = size.height * floor.horizon;
    let deep = size.height - top;
    let middle = size.width / 2.0;
    // A line that is `far` cells away is drawn this much closer to the
    // horizon than the lower edge is.
    let near = |far: f32| far.mul_add(0.35, 1.0).recip();
    for line in 0..LINES {
        let share = near(f32::from(line) - floor.phase);
        let y = share.mul_add(deep, top);
        let paint = stroke(fade(floor.color, share * 0.7), 1.0);
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &paint);
    }
    // Lines that leave through the sides are far out at the lower edge.
    let widest = middle * 8.0;
    let places = (0_u16..)
        .map(|index| f32::from(index) * floor.cell)
        .take_while(|place| *place < widest);
    for place in places {
        for part in 0..PARTS {
            let [far, close] = [part, part + 1].map(|part| {
                // From the last line that lies across the floor.
                (f32::from(part) / f32::from(PARTS)).mul_add(0.89, 0.11)
            });
            let paint = stroke(fade(floor.color, close * 0.7), 1.0);
            for side in [-1.0, 1.0] {
                let at = |share: f32| {
                    let x = (side * place).mul_add(share, middle);
                    Offset::new(x, share.mul_add(deep, top))
                };
                canvas.draw_line(at(far), at(close), &paint);
            }
        }
    }
}

impl From<RetroGrid> for Widget {
    fn from(value: RetroGrid) -> Self {
        Builder::new(move |context| {
            let color = value
                .color
                .unwrap_or_else(|| Theme::of(context).muted_foreground);
            Looping::new(value.period, move |phase| {
                let floor = Floor {
                    phase,
                    horizon: value.horizon,
                    cell: value.cell,
                    color,
                };
                ClipRect::new(filling(floor, draw)).into()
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
