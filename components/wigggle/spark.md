# Spark

A small line of values, such as the course of a share.

```sh
cargo incular add wigggle/spark
```

- Works with incular 0.1.6
- Also adds: drawing, letters

## ui/wigggle/spark.rs

```rust
//! A small line of values, such as the course of a share.

use super::super::{
    drawing::{fade, filling, stroke},
    letters::position,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    rendering::{FillRule, PathBuilder},
};

#[derive(Clone, PartialEq)]
struct Line {
    values: Vec<f32>,
    color: Color,
    /// The value that is marked.
    marked: Option<usize>,
}

/// It fills its parent. A dot marks the value `marked`.
#[must_use]
pub fn spark(values: &[f32], color: Color, marked: Option<usize>) -> Widget {
    let line = Line {
        values: values.to_vec(),
        color,
        marked,
    };
    filling(line, draw)
}

/// Where the values are in `size`, with room for the line and the dot.
fn places(values: &[f32], size: Size) -> Vec<Offset> {
    const ROOM: f32 = 5.0;
    let least = values.iter().copied().fold(f32::INFINITY, f32::min);
    let most = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let range = most - least;
    let steps = position(values.len()) - 1.0;
    let high = 2.0_f32.mul_add(-ROOM, size.height).max(0.0);
    let wide = 2.0_f32.mul_add(-ROOM, size.width).max(0.0);
    let place = |(index, value): (usize, &f32)| {
        // A line of equal values is in the middle.
        let share = if range > 0.0 {
            (value - least) / range
        } else {
            0.5
        };
        let along = position(index) / steps.max(1.0);
        Offset::new(along.mul_add(wide, ROOM), (1.0 - share).mul_add(high, ROOM))
    };
    values.iter().enumerate().map(place).collect()
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    let places = places(&line.values, size);
    let (Some(first), Some(last)) = (places.first(), places.last()) else {
        return;
    };
    let (mut path, mut area) = (PathBuilder::default(), PathBuilder::default());
    path.move_to(*first);
    area.move_to(*first);
    for place in &places[1..] {
        path.line_to(*place);
        area.line_to(*place);
    }
    area.line_to(Offset::new(last.x, size.height));
    area.line_to(Offset::new(first.x, size.height));
    area.close();
    let under = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, size.height),
        GradientStops::even(&[fade(line.color, 0.28), fade(line.color, 0.0)]),
    );
    canvas.draw_path(
        area.build().into(),
        &Paint::new().shader(under),
        FillRule::NonZero,
    );
    canvas.draw_path(
        path.build().into(),
        &stroke(line.color, 2.0),
        FillRule::NonZero,
    );
    if let Some(place) = line.marked.and_then(|index| places.get(index)) {
        canvas.draw_circle(*place, 4.0, &Paint::new().color(line.color));
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
