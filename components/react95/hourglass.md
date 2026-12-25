# Hourglass

The hourglass that asks for patience.

```sh
cargo incular add react95/hourglass
```

- Works with incular 0.1.6
- Also adds: drawing, motion, react95/classic, theme

## Usage

```rust
use crate::ui::react95::{hourglass::Hourglass, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let row = Row::new([
        Widget::from(Hourglass::new("Copying")),
        Text::new("Copying files. This can take a while.").into(),
    ])
    .spacing(16.0);
    Window::new("Please wait", row).into()
}
```

## ui/react95/hourglass.rs

```rust
//! The hourglass that asks for patience.

use super::{
    super::{drawing::drawing, motion::Looping, theme::Theme},
    classic::Classic,
};
use incular::prelude::*;
use std::{f32::consts::PI, time::Duration};

#[derive(Clone, Debug)]
pub struct Hourglass {
    label: String,
    size: f32,
}

impl Hourglass {
    /// `label` tells assistive technology what is going on, such as
    /// "Loading".
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: 32.0,
        }
    }

    /// The width and height. Defaults to 32.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl From<Hourglass> for Widget {
    fn from(value: Hourglass) -> Self {
        Builder::new(move |context| {
            let classic = Classic::of(&Theme::of(context));
            let size = Size::new(value.size, value.size);
            let glass = Looping::new(Duration::from_millis(2400), move |phase| {
                let glass = Glass {
                    phase,
                    line: classic.text,
                    fill: classic.canvas,
                    sand: classic.dark,
                };
                drawing(size, glass, draw)
            })
            .still(0.4);
            Semantics::new(glass)
                .role(SemanticRole::Status)
                .label(value.label.clone())
                .busy(true)
                .into()
        })
        .into()
    }
}

#[derive(PartialEq)]
struct Glass {
    phase: f32,
    line: Color,
    fill: Color,
    sand: Color,
}

/// Drawn on a grid of 32: the sand runs, then the glass turns over.
fn draw(glass: &Glass, canvas: &mut Canvas, size: Size) {
    const RUN: f32 = 0.8;
    const WAIST: f32 = 16.0;
    const TOP: f32 = 5.0;
    let ran = (glass.phase / RUN).min(1.0);
    let turn = ((glass.phase - RUN) / (1.0 - RUN)).max(0.0);
    canvas.save();
    canvas.scale(size.width / 32.0);
    canvas.translate(WAIST, WAIST);
    canvas.rotate(turn * PI);
    canvas.translate(-WAIST, -WAIST);

    let mut polygon = |points: &[(f32, f32)], paint: &Paint| {
        let points: Vec<Offset> = points.iter().map(|(x, y)| Offset::new(*x, *y)).collect();
        let mut path = Path::builder();
        path.add_polygon(&points, true);
        canvas.draw_path(path.build().into(), paint, FillRule::NonZero);
    };
    let bulbs = [
        (8.0, TOP),
        (24.0, TOP),
        (24.0, 9.0),
        (17.5, WAIST),
        (24.0, 23.0),
        (24.0, 27.0),
        (8.0, 27.0),
        (8.0, 23.0),
        (14.5, WAIST),
        (8.0, 9.0),
    ];
    polygon(&bulbs, &Paint::new().color(glass.fill));
    // What is left above the waist, and the heap below it.
    let sand = Paint::new().color(glass.sand);
    let left = 7.0 * (1.0 - ran);
    polygon(
        &[
            (WAIST - left, WAIST - left),
            (WAIST + left, WAIST - left),
            (WAIST, WAIST),
        ],
        &sand,
    );
    let heap = 7.0 * ran;
    polygon(
        &[
            (WAIST - heap, 27.0),
            (WAIST + heap, 27.0),
            (WAIST, 0.9f32.mul_add(-heap, 27.0)),
        ],
        &sand,
    );
    let line = Paint::new().color(glass.line).stroke().stroke_width(1.5);
    polygon(&bulbs, &line);
    let base = Paint::new().color(glass.line);
    for top in [2.0, 27.0] {
        polygon(
            &[(5.0, top), (27.0, top), (27.0, top + 3.0), (5.0, top + 3.0)],
            &base,
        );
    }
    canvas.restore();
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
