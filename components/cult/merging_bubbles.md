# Merging bubbles

Drops that flow into each other as they pass.

```sh
cargo incular add cult/merging_bubbles
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::cult::merging_bubbles::MergingBubbles;
use incular::prelude::*;

pub fn preview() -> Widget {
    MergingBubbles::new(220.0).into()
}
```

## Examples

### Colour

Small, beside a line of text.

```rust
use crate::ui::{cult::merging_bubbles::MergingBubbles, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    MergingBubbles::new(64.0).color(hex(0x7c_3a_ed)).into()
}
```

## ui/cult/merging_bubbles.rs

```rust
//! Drops that flow into each other as they pass.

use super::super::{
    drawing::{center, drawing, square},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
    time::Duration,
};

/// A decoration, such as while something is waited for.
#[derive(Clone, Debug)]
pub struct MergingBubbles {
    size: f32,
    color: Option<Color>,
}

impl MergingBubbles {
    /// As wide as `size`, and half as high.
    #[must_use]
    pub fn new(size: f32) -> Self {
        Self { size, color: None }
    }

    /// The default is the text colour of the theme.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Drops {
    phase: f32,
    color: Color,
}

#[derive(Clone, Copy)]
struct Drop {
    at: Offset,
    radius: f32,
}

fn draw(drops: &Drops, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let large = size.height * 0.36;
    let still = Drop {
        at: middle,
        radius: large,
    };
    let paint = Paint::new().color(drops.color);
    canvas.draw_circle(still.at, still.radius, &paint);
    let reach = large.mul_add(-0.6, size.width / 2.0);
    for (speed, late, part) in [(1.0, 0.0, 0.6), (2.0, 0.3, 0.42), (1.0, 0.55, 0.5)] {
        let angle = f32::mul_add(speed, drops.phase, late) * TAU;
        let at = Offset::new(
            angle.sin().mul_add(reach, middle.x),
            (angle * 2.0).sin().mul_add(size.height * 0.08, middle.y),
        );
        let drop = Drop {
            at,
            radius: large * part,
        };
        canvas.draw_circle(drop.at, drop.radius, &paint);
        if let Some(neck) = neck(still, drop) {
            canvas.draw_path(Arc::new(neck), &paint, FillRule::NonZero);
        }
    }
}

/// What holds two drops together while they are near enough: the space
/// between them, up to two circles that touch both.
fn neck(one: Drop, other: Drop) -> Option<Path> {
    let (x, y) = (other.at.x - one.at.x, other.at.y - one.at.y);
    let distance = x.hypot(y);
    let round = one.radius * 0.6;
    if distance <= (one.radius - other.radius).abs() {
        return None;
    }
    // Where the circles are, along the line through the drops and beside it.
    let (near, far) = (one.radius + round, other.radius + round);
    let along = f32::midpoint(distance, (near - far) * (near + far) / distance);
    let beside = near.mul_add(near, -(along * along)).max(0.0).sqrt();
    if beside <= round {
        return None;
    }
    let way = y.atan2(x);
    // At one side from the first drop to the other, and back at the other.
    let mut path = Path::builder();
    for (side, is_first) in [(1.0, true), (-1.0, false)] {
        let angle = way + (side * beside).atan2(along);
        let middle = Offset::new(
            angle.cos().mul_add(near, one.at.x),
            angle.sin().mul_add(near, one.at.y),
        );
        let towards = |drop: Drop| (drop.at.y - middle.y).atan2(drop.at.x - middle.x);
        let (from, to) = if is_first {
            (towards(one), towards(other))
        } else {
            (towards(other), towards(one))
        };
        let turn = (to - from + PI).rem_euclid(TAU) - PI;
        path.arc_to(square(middle, round), from, turn, is_first);
    }
    path.close();
    Some(path.build())
}

impl From<MergingBubbles> for Widget {
    fn from(value: MergingBubbles) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let size = Size::new(value.size, value.size / 2.0);
            Looping::new(Duration::from_secs(5), move |phase| {
                drawing(size, Drops { phase, color }, draw)
            })
            .still(0.2)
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
