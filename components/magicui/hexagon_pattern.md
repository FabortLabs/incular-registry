# Hexagon pattern

Hexagons for a background.

```sh
cargo incular add magicui/hexagon_pattern
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::magicui::hexagon_pattern::HexagonPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    HexagonPattern::new()
        .lit([[2, 1], [3, 3], [5, 2], [7, 4], [8, 1]])
        .into()
}
```

## Examples

### With gaps

```rust
use crate::ui::magicui::hexagon_pattern::HexagonPattern;
use incular::prelude::*;

pub fn gaps() -> Widget {
    HexagonPattern::new().radius(18.0).gap(6.0).into()
}
```

## ui/magicui/hexagon_pattern.rs

```rust
//! Hexagons for a background.

use super::super::{
    drawing::{fade, filling, stroke},
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::PI, rc::Rc, sync::Arc};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Debug)]
pub struct HexagonPattern {
    radius: f32,
    gap: f32,
    lit: Rc<[[u16; 2]]>,
}

impl Default for HexagonPattern {
    fn default() -> Self {
        Self::new()
    }
}

impl HexagonPattern {
    #[must_use]
    pub fn new() -> Self {
        Self {
            radius: 28.0,
            gap: 0.0,
            lit: Rc::new([]),
        }
    }

    /// From the middle of a hexagon to its corners, at least 4.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(4.0);
        self
    }

    /// The space between hexagons.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The column and row of every hexagon that is filled.
    #[must_use]
    pub fn lit(mut self, cells: impl IntoIterator<Item = [u16; 2]>) -> Self {
        self.lit = cells.into_iter().collect();
        self
    }
}

#[derive(PartialEq)]
struct Hexagons {
    radius: f32,
    gap: f32,
    lit: Rc<[[u16; 2]]>,
    line: Color,
    light: Color,
}

fn draw(pattern: &Hexagons, canvas: &mut Canvas, size: Size) {
    // The distance between columns and between rows.
    let across = 3.0_f32.sqrt().mul_add(pattern.radius, pattern.gap);
    let down = 1.5f32.mul_add(pattern.radius, pattern.gap * 3.0_f32.sqrt() / 2.0);
    let (line, light) = (
        stroke(pattern.line, 1.0),
        Paint::new().color(fade(pattern.light, 0.25)),
    );
    for row in
        (0_u16..).take_while(|row| f32::from(*row).mul_add(down, -pattern.radius) < size.height)
    {
        let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
        for column in
            (0_u16..).take_while(|column| (f32::from(*column) - 1.0) * across < size.width)
        {
            let middle = Offset::new((f32::from(column) + shift) * across, f32::from(row) * down);
            let mut hexagon = Path::builder();
            for corner in 0_u8..6 {
                let (sin, cos) = f32::from(corner).mul_add(PI / 3.0, PI / 6.0).sin_cos();
                let at = Offset::new(
                    cos.mul_add(pattern.radius, middle.x),
                    sin.mul_add(pattern.radius, middle.y),
                );
                if corner == 0 {
                    hexagon.move_to(at);
                } else {
                    hexagon.line_to(at);
                }
            }
            hexagon.close();
            let hexagon = Arc::new(hexagon.build());
            if pattern.lit.contains(&[column, row]) {
                canvas.draw_path(hexagon.clone(), &light, FillRule::NonZero);
            }
            canvas.draw_path(hexagon, &line, FillRule::NonZero);
        }
    }
}

impl From<HexagonPattern> for Widget {
    fn from(value: HexagonPattern) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let hexagons = Hexagons {
                radius: value.radius,
                gap: value.gap,
                lit: value.lit.clone(),
                line: theme.border,
                light: theme.muted_foreground,
            };
            ClipRect::new(filling(hexagons, draw)).into()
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
