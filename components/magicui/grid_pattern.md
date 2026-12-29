# Grid pattern

A grid for a background, whose cells can light up.

```sh
cargo incular add magicui/grid_pattern
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::magicui::grid_pattern::GridPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    GridPattern::new()
        .lit([[1, 1], [3, 4], [5, 2], [7, 5], [9, 1], [10, 3]])
        .into()
}
```

## Examples

### Dashed

```rust
use crate::ui::magicui::grid_pattern::GridPattern;
use incular::prelude::*;

pub fn dashed() -> Widget {
    GridPattern::new().spacing(24.0).dashed(4.0, 3.0).into()
}
```

### Blinking

Cells light up and go out, here and there.

```rust
use crate::ui::magicui::grid_pattern::GridPattern;
use incular::prelude::*;

pub fn blinking() -> Widget {
    GridPattern::new().spacing(28.0).blinking(24).into()
}
```

### Under the pointer

The cell under the pointer is lit.

```rust
use crate::ui::magicui::grid_pattern::GridPattern;
use incular::prelude::*;

pub fn pointer() -> Widget {
    GridPattern::new().follows_pointer(true).into()
}
```

## ui/magicui/grid_pattern.rs

```rust
//! A grid for a background, whose cells can light up.

use super::super::{
    drawing::{dashes, fade, filling, scatter, stroke},
    motion::Looping,
    pointer::following,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::PI, rc::Rc, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Debug, PartialEq)]
pub struct GridPattern {
    spacing: f32,
    dash: Option<[f32; 2]>,
    lit: Rc<[[u16; 2]]>,
    blinking: u16,
    follows: bool,
}

impl Default for GridPattern {
    fn default() -> Self {
        Self::new()
    }
}

impl GridPattern {
    #[must_use]
    pub fn new() -> Self {
        Self {
            spacing: 40.0,
            dash: None,
            lit: Rc::new([]),
            blinking: 0,
            follows: false,
        }
    }

    /// The size of a cell. It is at least 4, so that a mistake cannot ask
    /// for millions of lines.
    #[must_use]
    pub const fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(4.0);
        self
    }

    /// Breaks the lines up: `on` is drawn, `off` is left out.
    #[must_use]
    pub const fn dashed(mut self, on: f32, off: f32) -> Self {
        self.dash = Some([on, off]);
        self
    }

    /// The column and row of every cell that is lit all the time.
    #[must_use]
    pub fn lit(mut self, cells: impl IntoIterator<Item = [u16; 2]>) -> Self {
        self.lit = cells.into_iter().collect();
        self
    }

    /// Lets this many cells light up and go out, here and there.
    #[must_use]
    pub const fn blinking(mut self, count: u16) -> Self {
        self.blinking = count;
        self
    }

    /// Lights the cell under the pointer.
    #[must_use]
    pub const fn follows_pointer(mut self, follows: bool) -> Self {
        self.follows = follows;
        self
    }

    fn build(&self, theme: &Theme, pointer: Option<Offset>) -> Widget {
        let grid = Grid {
            pattern: self.clone(),
            line: theme.border,
            light: theme.muted_foreground,
            pointer,
            phase: 0.0,
        };
        if self.blinking == 0 {
            return filling(grid, draw);
        }
        Looping::new(Duration::from_secs(24), move |phase| {
            let grid = Grid {
                phase,
                ..grid.clone()
            };
            filling(grid, draw)
        })
        .still(0.3)
        .into()
    }
}

#[derive(Clone, PartialEq)]
struct Grid {
    pattern: GridPattern,
    line: Color,
    light: Color,
    pointer: Option<Offset>,
    phase: f32,
}

/// The cells that blink at `phase`, each with how bright it is.
fn blinking(count: u16, phase: f32) -> impl Iterator<Item = ([f32; 2], f32)> {
    /// How often a cell lights up in one round, each time elsewhere.
    const TURNS: f32 = 6.0;
    (0..count).map(move |index| {
        let own = phase
            .mul_add(TURNS, scatter(index) * TURNS)
            .rem_euclid(TURNS);
        let turn = (0_u16..6)
            .take_while(|turn| f32::from(*turn) <= own)
            .last()
            .unwrap_or_default();
        let seed = index.wrapping_mul(6).wrapping_add(turn);
        let light = (own.fract() * PI).sin();
        ([scatter(seed), scatter(seed ^ 0x2b2b)], light)
    })
}

fn draw(grid: &Grid, canvas: &mut Canvas, size: Size) {
    let spacing = grid.pattern.spacing;
    let mut cell = |column: f32, row: f32, light: f32| {
        let corner = Offset::new(column * spacing, row * spacing);
        let square = Rect::from_origin_size(corner, Size::new(spacing, spacing));
        let paint = Paint::new().color(fade(grid.light, light * 0.25));
        canvas.draw_rect(square, &paint);
    };
    for [column, row] in grid.pattern.lit.iter() {
        cell(f32::from(*column), f32::from(*row), 1.0);
    }
    let (columns, rows) = (size.width / spacing, size.height / spacing);
    for ([x, y], light) in blinking(grid.pattern.blinking, grid.phase) {
        cell((x * columns).floor(), (y * rows).floor(), light);
    }
    if let Some(at) = grid.pointer.filter(|_| grid.pattern.follows) {
        cell((at.x / spacing).floor(), (at.y / spacing).floor(), 1.0);
    }

    let paint = stroke(grid.line, 1.0);
    let mut line = |from: Offset, to: Offset| match grid.pattern.dash {
        Some([on, off]) => {
            for [from, to] in dashes(&[from, to], on, off) {
                canvas.draw_line(from, to, &paint);
            }
        }
        None => canvas.draw_line(from, to, &paint),
    };
    let places = |end: f32| {
        (0_u16..)
            .map(move |index| f32::from(index).mul_add(spacing, 0.5))
            .take_while(move |place| *place < end)
    };
    for x in places(size.width) {
        line(Offset::new(x, 0.0), Offset::new(x, size.height));
    }
    for y in places(size.height) {
        line(Offset::new(0.0, y), Offset::new(size.width, y));
    }
}

impl From<GridPattern> for Widget {
    fn from(value: GridPattern) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            if !value.follows {
                return ClipRect::new(value.build(&theme, None)).into();
            }
            let value = value.clone();
            following(move |at| ClipRect::new(value.build(&theme, at)).into())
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
