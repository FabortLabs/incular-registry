# Drifting gradient

A background of blurred colours that drift past each other.

```sh
cargo incular add fancy/drifting_gradient
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion

## Usage

```rust
use crate::ui::{fancy::drifting_gradient::DriftingGradient, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let colors = [0x00f4_72b6, 0x0060_a5fa, 0x00fb_bf24, 0x00a7_8bfa];
    show(DriftingGradient::new(colors.map(hex)))
}

fn show(gradient: DriftingGradient) -> Widget {
    let gradient = SizedBox::new().width(420.0).height(220.0).child(gradient);
    ClipRRect::new(16.0, gradient).into()
}
```

## Examples

### Slow and soft

```rust
use crate::ui::{fancy::drifting_gradient::DriftingGradient, theme::hex};
use incular::prelude::*;
use std::time::Duration;

pub fn soft() -> Widget {
    let colors = [0x0034_d399, 0x0038_bdf8, 0x0081_8cf8];
    show(
        DriftingGradient::new(colors.map(hex))
            .blur(70.0)
            .period(Duration::from_secs(40)),
    )
}

fn show(gradient: DriftingGradient) -> Widget {
    let gradient = SizedBox::new().width(420.0).height(220.0).child(gradient);
    ClipRRect::new(16.0, gradient).into()
}
```

## ui/fancy/drifting_gradient.rs

```rust
//! A background of blurred colours that drift past each other.

use super::super::{
    drawing::{filling, scatter},
    letters::position,
    motion::Looping,
};
use incular::{prelude::*, widgets::ImageFiltered};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// It fills its parent.
#[derive(Clone, Debug)]
pub struct DriftingGradient {
    colors: Rc<[Color]>,
    blur: f32,
    period: Duration,
}

impl DriftingGradient {
    #[must_use]
    pub fn new(colors: impl IntoIterator<Item = Color>) -> Self {
        Self {
            colors: colors.into_iter().collect(),
            blur: 40.0,
            period: Duration::from_secs(16),
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub const fn blur(mut self, sigma: f32) -> Self {
        self.blur = sigma;
        self
    }

    /// How long it takes until all are where they started. Defaults to 16
    /// seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Drift {
    colors: Rc<[Color]>,
    phase: f32,
}

fn draw(drift: &Drift, canvas: &mut Canvas, size: Size) {
    let side = size.width.max(size.height);
    for (index, color) in drift.colors.iter().enumerate() {
        let seed = u16::try_from(index * 5).unwrap_or(u16::MAX);
        let chance = |more: u16| scatter(seed.wrapping_add(more));
        // Whole rounds, so that the end meets the start.
        let rounds = position(index % 2) + 1.0;
        let sway = |start: f32, rounds: f32| (rounds.mul_add(drift.phase, start) * TAU).sin();
        let middle = Offset::new(
            sway(chance(0), rounds).mul_add(0.35, 0.5) * size.width,
            sway(chance(1), 3.0 - rounds).mul_add(0.35, 0.5) * size.height,
        );
        let radius = chance(2).mul_add(0.15, 0.25) * side;
        canvas.draw_circle(middle, radius, &Paint::new().color(*color));
    }
}

impl From<DriftingGradient> for Widget {
    fn from(value: DriftingGradient) -> Self {
        let colors = value.colors;
        let drifting = Looping::new(value.period, move |phase| {
            let colors = colors.clone();
            filling(Drift { colors, phase }, draw)
        });
        ClipRect::new(ImageFiltered::blur(value.blur, drifting)).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
