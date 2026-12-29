# Section band

Edges for the sections of a page: battlements, teeth, stairs and slopes.

```sh
cargo incular add cult/section_band
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{
    cult::section_band::{BandShape, SectionBand},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let color = theme.primary;
        let text = Text::new("A section of its own")
            .style(Theme::title(theme.primary_foreground))
            .align(TextAlign::Center);
        let middle = Container::new()
            .color(color)
            .padding(EdgeInsets::symmetric(16.0, 32.0))
            .child(text);
        Column::new([
            SectionBand::new(BandShape::Slope).color(color).into(),
            Widget::from(middle),
            SectionBand::new(BandShape::Slope)
                .color(color)
                .flipped()
                .mirrored()
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    })
    .into()
}
```

## Examples

### Shapes

```rust
use crate::ui::cult::section_band::{BandShape, SectionBand};
use incular::prelude::*;

pub fn shapes() -> Widget {
    let shapes = [
        BandShape::Ramp,
        BandShape::Valley,
        BandShape::Tab,
        BandShape::Castle(7),
        BandShape::Zigzag(12),
        BandShape::Stairs(6),
        BandShape::Pyramid(4),
        BandShape::Waves(5),
    ];
    Column::new(shapes.map(|shape| SectionBand::new(shape).height(32.0)))
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0)
        .into()
}
```

### Line

```rust
use crate::ui::{
    cult::section_band::{BandShape, SectionBand},
    theme::Theme,
};
use incular::prelude::*;

pub fn line() -> Widget {
    Builder::new(|context| {
        SectionBand::new(BandShape::Tab)
            .line(Theme::of(context).muted_foreground)
            .into()
    })
    .into()
}
```

## ui/cult/section_band.rs

```rust
//! Edges for the sections of a page: battlements, teeth, stairs and slopes.

use super::super::{drawing::filling, theme::Theme};
use incular::{prelude::*, rendering::FillRule};
use std::sync::Arc;

/// The outline of the upper side.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BandShape {
    /// Flat, then a slope down.
    #[default]
    Slope,
    /// A long slope up, then flat.
    Ramp,
    /// Lower in the middle, with a slope at each side.
    Valley,
    /// With square teeth, as many as you say.
    Castle(u8),
    /// With pointed teeth, as many as you say.
    Zigzag(u8),
    /// A tab in the middle.
    Tab,
    /// Down to the right, as many steps as you say.
    Stairs(u8),
    /// Up to the middle and down again, as many steps as you say.
    Pyramid(u8),
    /// As many waves as you say.
    Waves(u8),
}

/// Fills its width. Put it over a section of the same color.
#[derive(Clone, Copy, Debug)]
pub struct SectionBand {
    shape: BandShape,
    color: Option<Color>,
    line: Option<Color>,
    height: f32,
    flipped: bool,
    mirrored: bool,
}

impl SectionBand {
    #[must_use]
    pub const fn new(shape: BandShape) -> Self {
        Self {
            shape,
            color: None,
            line: None,
            height: 48.0,
            flipped: false,
            mirrored: false,
        }
    }

    /// Defaults to the muted color of the theme.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Draws the edge too.
    #[must_use]
    pub const fn line(mut self, color: Color) -> Self {
        self.line = Some(color);
        self
    }

    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Upside down, to end a section.
    #[must_use]
    pub const fn flipped(mut self) -> Self {
        self.flipped = true;
        self
    }

    /// With left and right exchanged.
    #[must_use]
    pub const fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }
}

/// Where the edge goes from left to right. Both parts go from 0 to 1, and 0 is
/// the upper side.
fn outline(shape: BandShape) -> Vec<(f32, f32)> {
    let steps = |count: u8, from: f32, to: f32, down: bool| {
        let all = f32::from(count.max(1));
        let width = (to - from) / all;
        (0..count.max(1)).flat_map(move |step| {
            let at = f32::from(step);
            let level = if down {
                at / all
            } else {
                1.0 - (at + 1.0) / all
            };
            let start = at.mul_add(width, from);
            [(start, level), (start + width, level)]
        })
    };
    match shape {
        BandShape::Slope => vec![(0.0, 0.0), (0.72, 0.0), (1.0, 1.0)],
        BandShape::Ramp => vec![(0.0, 1.0), (0.17, 0.0), (1.0, 0.0)],
        BandShape::Valley => vec![(0.0, 0.0), (0.17, 1.0), (0.83, 1.0), (1.0, 0.0)],
        BandShape::Tab => vec![
            (0.0, 1.0),
            (0.36, 1.0),
            (0.39, 0.0),
            (0.61, 0.0),
            (0.64, 1.0),
            (1.0, 1.0),
        ],
        BandShape::Castle(count) => {
            // Starts and ends with a tooth.
            let count = count.max(2);
            let pieces = f32::from(count).mul_add(2.0, -1.0);
            let teeth = (0..count).flat_map(|tooth| {
                let start = f32::from(tooth) * 2.0 / pieces;
                let end = start + 1.0 / pieces;
                [(start, 1.0), (start, 0.0), (end, 0.0), (end, 1.0)]
            });
            teeth.collect()
        }
        BandShape::Zigzag(count) => {
            let all = f32::from(count.max(1));
            let teeth = (0..count.max(1)).flat_map(|tooth| {
                let start = f32::from(tooth) / all;
                [(start, 1.0), (start + 0.5 / all, 0.0)]
            });
            teeth.chain([(1.0, 1.0)]).collect()
        }
        BandShape::Stairs(count) => steps(count, 0.0, 1.0, true).collect(),
        BandShape::Pyramid(count) => {
            let up = steps(count, 0.0, 0.5, false);
            up.chain(steps(count, 0.5, 1.0, true)).collect()
        }
        BandShape::Waves(count) => {
            let turns = f32::from(count.max(1)) * std::f32::consts::TAU;
            let points = (0_u8..=200).map(|at| {
                let x = f32::from(at) / 200.0;
                (x, (x * turns).cos().mul_add(-0.5, 0.5))
            });
            points.collect()
        }
    }
}

#[derive(PartialEq)]
struct Edge {
    shape: BandShape,
    color: Color,
    line: Option<Color>,
    flipped: bool,
    mirrored: bool,
}

fn draw(edge: &Edge, canvas: &mut Canvas, size: Size) {
    // Whole inside, with the line.
    let room = size.height - 1.0;
    let place = |(x, y): (f32, f32)| {
        let x = if edge.mirrored { 1.0 - x } else { x };
        let y = y.mul_add(room, 0.5);
        let y = if edge.flipped { size.height - y } else { y };
        Offset::new(x * size.width, y)
    };
    let points: Vec<Offset> = outline(edge.shape).into_iter().map(place).collect();
    let foot = if edge.flipped { 0.0 } else { size.height };
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let ends = [Offset::new(last.x, foot), Offset::new(first.x, foot)];
    let shape: Vec<Offset> = points.iter().copied().chain(ends).collect();
    let path = |points: &[Offset], closed| {
        let mut path = Path::builder();
        path.add_polygon(points, closed);
        Arc::new(path.build())
    };
    let fill = Paint::new().color(edge.color);
    canvas.draw_path(path(&shape, true), &fill, FillRule::NonZero);
    if let Some(line) = edge.line {
        let line = super::super::drawing::stroke(line, 1.0);
        canvas.draw_path(path(&points, false), &line, FillRule::NonZero);
    }
}

impl From<SectionBand> for Widget {
    fn from(value: SectionBand) -> Self {
        Builder::new(move |context| {
            let edge = Edge {
                shape: value.shape,
                color: value.color.unwrap_or_else(|| Theme::of(context).muted),
                line: value.line,
                flipped: value.flipped,
                mirrored: value.mirrored,
            };
            SizedBox::new()
                .height(value.height)
                .child(filling(edge, draw))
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
