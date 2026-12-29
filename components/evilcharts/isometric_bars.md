# Isometric bars

Solid blocks, of which the highest stands out.

```sh
cargo incular add evilcharts/isometric_bars
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/single_bars, motion, theme

## Usage

```rust
use crate::ui::evilcharts::isometric_bars::IsometricBars;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 28.0),
        ("February", 34.0),
        ("March", 22.0),
        ("April", 41.0),
        ("May", 47.0),
        ("June", 31.0),
        ("July", 38.0),
    ];
    IsometricBars::new("Income per month, in thousands", months).into()
}
```

## ui/evilcharts/isometric_bars.rs

```rust
//! Solid blocks, of which the highest stands out.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        motion::glide,
        theme::{Theme, hex},
    },
    chart::{HEIGHT, float, number},
    single_bars::Bars,
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc, time::Duration};

/// How far the blocks go back.
const DEPTH: f32 = 10.0;

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct IsometricBars {
    bars: Bars,
    color: Color,
}

impl IsometricBars {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        bars: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            bars: Bars::new(label.into(), bars),
            color: hex(0x16_a3_4a),
        }
    }

    /// Of the highest block. Defaults to green.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let (at, best) = (hovered.get(), self.bars.best());
        let (shares, color) = (self.bars.shares(), self.color);
        let blocks = glide(0.0, 1.0, Duration::from_millis(900), move |grown| {
            let blocks = Blocks {
                shares: shares.clone(),
                best,
                hovered: at,
                colors: [theme.foreground, color],
                back: theme.background,
                grown,
            };
            filling(blocks, draw)
        });
        let shown = at.or(best);
        let told = shown.map_or_else(String::new, |place| {
            format!(
                "{}: {}",
                self.bars.names[place],
                number(self.bars.values[place])
            )
        });
        let told = Text::new(told).style(Theme::label(theme.foreground));
        let chart = Column::new([
            Widget::from(told),
            Expanded::new(self.bars.framed(&theme, blocks, hovered)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0);
        LimitedBox::new(self.bars.told(chart))
            .max_height(HEIGHT)
            .into()
    }
}

#[derive(PartialEq)]
struct Blocks {
    shares: Rc<[f32]>,
    best: Option<usize>,
    hovered: Option<usize>,
    /// Of the others and of the highest.
    colors: [Color; 2],
    back: Color,
    grown: f32,
}

fn draw(blocks: &Blocks, canvas: &mut Canvas, size: Size) {
    let count = float(blocks.shares.len().max(1));
    let band = size.width / count;
    let width = (band * 0.6).clamp(4.0, 44.0);
    for (place, share) in blocks.shares.iter().enumerate() {
        // Each starts a little after the one before it.
        let late = float(place) / count * 0.5;
        let grown = ((blocks.grown - late) * 2.0).clamp(0.0, 1.0);
        let height = share * (size.height - DEPTH) * grown;
        if height < 1.0 {
            continue;
        }
        let left = float(place).mul_add(band, (band - width - DEPTH) / 2.0);
        let (right, top, bottom) = (left + width, size.height - height, size.height);
        let own = blocks.colors[usize::from(blocks.best == Some(place))];
        let own = if blocks.hovered == Some(place) {
            own.lerp_unclamped(blocks.back, 0.2)
        } else {
            own
        };
        let mut face = |points: [(f32, f32); 4], color: Color| {
            let points = points.map(|(x, y)| Offset::new(x, y));
            let mut path = Path::builder();
            path.move_to(points[0])
                .line_to(points[1])
                .line_to(points[2])
                .line_to(points[3])
                .close();
            let path = Arc::new(path.build());
            canvas.draw_path(path, &Paint::new().color(color), FillRule::NonZero);
        };
        let (back, up) = (right + DEPTH, top - DEPTH);
        face(
            [(left, top), (right, top), (right, bottom), (left, bottom)],
            own,
        );
        face(
            [(left, top), (right, top), (back, up), (left + DEPTH, up)],
            own.lerp_unclamped(blocks.back, 0.35),
        );
        let side = [
            (right, top),
            (back, up),
            (back, bottom - DEPTH),
            (right, bottom),
        ];
        face(side, own.lerp_unclamped(blocks.back, 0.6));
        let front = Rect::from_origin_size(Offset::new(left, top), Size::new(width, height));
        canvas.save();
        canvas.clip_rect(front, incular::rendering::ClipOp::Intersect, true);
        let line = stroke(fade(blocks.back, 0.18), 1.0);
        for at in super::super::drawing::middles(width + height, 5.0) {
            let (from, to) = (left + at, left + at - height);
            canvas.draw_line(Offset::new(from, top), Offset::new(to, bottom), &line);
        }
        canvas.restore();
    }
}

impl From<IsometricBars> for Widget {
    fn from(value: IsometricBars) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        )
    }
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
