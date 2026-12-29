# Topo background

The contour lines of a map whose hills move slowly.

```sh
cargo incular add kokonutui/topo_background
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::kokonutui::topo_background::TopoBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    land(TopoBackground::new())
}

fn land(land: TopoBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(land)
        .into()
}
```

## Examples

### Colour and levels

```rust
use crate::ui::{kokonutui::topo_background::TopoBackground, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    land(TopoBackground::new().color(hex(0x0016_a34a)).levels(16))
}

fn land(land: TopoBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(land)
        .into()
}
```

## ui/kokonutui/topo_background.rs

```rust
//! The contour lines of a map whose hills move slowly.

use super::super::{
    drawing::{fade, filling, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug)]
pub struct TopoBackground {
    color: Option<Color>,
    levels: u8,
    period: Duration,
}

impl TopoBackground {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: None,
            levels: 9,
            period: Duration::from_secs(24),
        }
    }

    /// Defaults to the colour of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How many heights have a line. Defaults to 9.
    #[must_use]
    pub const fn levels(mut self, levels: u8) -> Self {
        self.levels = levels;
        self
    }

    /// How long the hills take to come back. Defaults to 24 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl Default for TopoBackground {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq)]
struct Land {
    color: Color,
    levels: u8,
    phase: f32,
}

/// The height at a place, about from -1 to 1.
fn height(at: Offset, phase: f32) -> f32 {
    let turn = phase * TAU;
    let one = at.x.mul_add(0.013, turn.sin()).sin() * at.y.mul_add(0.017, turn.cos()).cos();
    let two =
        at.x.mul_add(0.007, at.y.mul_add(0.011, turn.cos() * 1.4))
            .sin();
    let three = at.x.mul_add(0.021, at.y.mul_add(-0.016, turn.sin())).cos();
    three.mul_add(0.25, one.mul_add(0.45, two * 0.4))
}

fn draw(land: &Land, canvas: &mut Canvas, size: Size) {
    const CELL: f32 = 9.0;
    let count = |length: f32| (length / CELL).ceil().min(400.0);
    let (columns, rows) = (count(size.width), count(size.height));
    let step = 2.0 / (f32::from(land.levels) + 1.0);
    let paints = [
        stroke(fade(land.color, 0.16), 1.0),
        stroke(fade(land.color, 0.34), 1.4),
    ];
    for cell in 0..=u16::MAX {
        let row = (f32::from(cell) / columns).floor();
        if row >= rows {
            break;
        }
        let column = row.mul_add(-columns, f32::from(cell));
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(x, y)| Offset::new((column + x) * CELL, (row + y) * CELL));
        let heights = corners.map(|corner| height(corner, land.phase));
        for level in 1..=land.levels {
            let line = f32::from(level).mul_add(step, -1.0);
            // Where the line crosses each edge of the cell.
            let mut crossed = (0..4_usize).filter_map(|edge| {
                let next = (edge + 1) % 4;
                let (a, b) = (heights[edge], heights[next]);
                ((a < line) != (b < line))
                    .then(|| corners[edge].lerp(&corners[next], (line - a) / (b - a)))
            });
            // Every third line is a strong one.
            let paint = &paints[usize::from(level % 3 == 0)];
            while let (Some(from), Some(to)) = (crossed.next(), crossed.next()) {
                canvas.draw_line(from, to, paint);
            }
        }
    }
}

impl From<TopoBackground> for Widget {
    fn from(value: TopoBackground) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let levels = value.levels;
            let land = Looping::new(value.period, move |phase| {
                filling(
                    Land {
                        color,
                        levels,
                        phase,
                    },
                    draw,
                )
            });
            IgnorePointer::new(ExcludeSemantics::new(ClipRect::new(land))).into()
        })
        .into()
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
