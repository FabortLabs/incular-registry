# Grid beam

Beams of light that run along the lines of a grid.

```sh
cargo incular add cult/grid_beam
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{cult::grid_beam::GridBeam, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    GridBeam::new(3, 4, cells()).into()
}

/// Twelve names of three letters.
fn cells() -> Widget {
    Builder::new(|context| {
        let style = Theme::mono(Theme::small(Theme::of(context).muted_foreground));
        let rows = [
            ["OSL", "BGO", "TRD", "SVG"],
            ["CPH", "AAR", "ARN", "GOT"],
            ["HEL", "TMP", "KEF", "DUB"],
        ];
        let rows = rows.map(|row| {
            let row = row.map(|name| {
                let name = Text::new(name).style(style.clone());
                Expanded::new(Center::new(name))
            });
            SizedBox::new().height(72.0).child(Row::new(row))
        });
        Column::new(rows).main_axis_size(MainAxisSize::Min).into()
    })
    .into()
}
```

## Examples

### Colors

```rust
use crate::ui::{cult::grid_beam::GridBeam, theme::{Theme, hex}};
use incular::prelude::*;

pub fn colors() -> Widget {
    let colors = [0x000e_a5e9, 0x22_d3_ee, 0x81_8c_f8].map(hex);
    GridBeam::new(3, 4, cells()).colors(colors).into()
}

/// Twelve names of three letters.
fn cells() -> Widget {
    Builder::new(|context| {
        let style = Theme::mono(Theme::small(Theme::of(context).muted_foreground));
        let rows = [
            ["OSL", "BGO", "TRD", "SVG"],
            ["CPH", "AAR", "ARN", "GOT"],
            ["HEL", "TMP", "KEF", "DUB"],
        ];
        let rows = rows.map(|row| {
            let row = row.map(|name| {
                let name = Text::new(name).style(style.clone());
                Expanded::new(Center::new(name))
            });
            SizedBox::new().height(72.0).child(Row::new(row))
        });
        Column::new(rows).main_axis_size(MainAxisSize::Min).into()
    })
    .into()
}
```

## ui/cult/grid_beam.rs

```rust
//! Beams of light that run along the lines of a grid.

use super::super::{
    drawing::{fade, filling, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{
    config::StackFit,
    painting::{GradientStops, LinearGradient, RadialGradient},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

/// Goes behind `child`, and is as large as it. Give `child` the same rows and
/// columns to have a beam between its cells.
#[derive(Clone)]
pub struct GridBeam {
    child: Widget,
    rows: u8,
    columns: u8,
    colors: Rc<[Color]>,
}

impl GridBeam {
    #[must_use]
    pub fn new(rows: u8, columns: u8, child: impl Into<Widget>) -> Self {
        let colors = [
            0x00ff_3264,
            0x28_b4_dc,
            0x32_c8_50,
            0xb4_28_f0,
            0xff_a0_1e,
            0x64_46_ff,
        ];
        Self {
            child: child.into(),
            rows: rows.max(1),
            columns: columns.max(1),
            colors: colors.map(hex).into(),
        }
    }

    /// The beams take turns in these.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }
}

#[derive(PartialEq)]
struct Beams {
    rows: u8,
    columns: u8,
    colors: Rc<[Color]>,
    line: Color,
    phase: f32,
}

fn draw(beams: &Beams, canvas: &mut Canvas, size: Size) {
    canvas.save();
    canvas.clip_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        incular::rendering::ClipOp::Intersect,
        true,
    );
    let line = stroke(beams.line, 1.0);
    // Along `y` when it is a column.
    let mut run = |upright: bool, at: f32, place: u8| {
        let point = |along: f32| {
            if upright {
                Offset::new(at, along)
            } else {
                Offset::new(along, at)
            }
        };
        let length = if upright { size.height } else { size.width };
        canvas.draw_line(point(0.0), point(length), &line);
        let count = beams.colors.len().max(1);
        let pick = usize::from(place) * 2 + usize::from(upright);
        let Some(color) = beams.colors.get(pick % count).copied() else {
            return;
        };
        // Whole rounds, so that the loop has no seam.
        let rounds = f32::from(place % 3 + 2);
        let start = f32::from(place).mul_add(0.37, if upright { 0.5 } else { 0.0 });
        let reach = length.mul_add(0.16, 20.0);
        let way = beams.phase.mul_add(rounds, start).fract();
        let middle = way.mul_add(2.0_f32.mul_add(reach, length), -reach);
        let (from, to) = (point(middle - reach), point(middle + reach));
        let light = color.lerp_unclamped(Color::WHITE, 0.4);
        let stops = GradientStops::even(&[fade(color, 0.0), color, light, color, fade(color, 0.0)]);
        let beam = LinearGradient::new(from, to, stops);
        let beam = Paint::new().brush(beam).stroke().stroke_width(1.5);
        canvas.draw_line(from, to, &beam);
        let glow = GradientStops::even(&[fade(color, 0.3), fade(color, 0.0)]);
        let glow = RadialGradient::new(point(middle), reach * 0.7, glow);
        canvas.draw_circle(point(middle), reach * 0.7, &Paint::new().brush(glow));
    };
    for row in 1..beams.rows {
        let y = size.height * f32::from(row) / f32::from(beams.rows);
        run(false, y, row);
    }
    for column in 1..beams.columns {
        let x = size.width * f32::from(column) / f32::from(beams.columns);
        run(true, x, column);
    }
    canvas.restore();
}

impl From<GridBeam> for Widget {
    fn from(value: GridBeam) -> Self {
        Builder::new(move |context| {
            let line = Theme::of(context).border;
            let (rows, columns, colors) = (value.rows, value.columns, value.colors.clone());
            let beams = Looping::new(Duration::from_secs(12), move |phase| {
                let beams = Beams {
                    rows,
                    columns,
                    colors: colors.clone(),
                    line,
                    phase,
                };
                filling(beams, draw)
            });
            Stack::new([
                Positioned::new(beams)
                    .left(0.0)
                    .right(0.0)
                    .top(0.0)
                    .bottom(0.0)
                    .into(),
                value.child.clone(),
            ])
            .fit(StackFit::Passthrough)
            .into()
        })
        .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
