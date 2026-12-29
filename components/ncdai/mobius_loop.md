# Mobius loop

A line that turns from a circle into an eight and back, without end.

```sh
cargo incular add ncdai/mobius_loop
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::ncdai::mobius_loop::MobiusLoop;
use incular::prelude::*;

pub fn preview() -> Widget {
    MobiusLoop::new("Thinking").size(64.0).into()
}
```

## Examples

### Next to text

```rust
use crate::ui::{ncdai::mobius_loop::MobiusLoop, theme::Theme};
use incular::prelude::*;

pub fn text() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).muted_foreground;
        let text = Text::new("Thinking it over").style(Theme::text(color));
        let ring = MobiusLoop::new("Thinking").size(20.0).color(color);
        Row::new([Widget::from(ring), text.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}
```

## ui/ncdai/mobius_loop.rs

```rust
//! A line that turns from a circle into an eight and back, without end.

use super::super::{
    drawing::{drawing, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{
    f32::consts::{FRAC_PI_3, TAU},
    time::Duration,
};

/// `label` says what goes on, such as `Thinking`.
#[derive(Clone, Debug)]
pub struct MobiusLoop {
    label: String,
    size: f32,
    color: Option<Color>,
}

impl MobiusLoop {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: 24.0,
            color: None,
        }
    }

    /// The width and height. Defaults to 24.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Defaults to the theme's foreground.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Twist {
    phase: f32,
    color: Color,
}

/// A ring seen while it is twisted: `twist` goes from a circle at 1 through
/// an eight at 0 to the same circle the other way round at -1.
fn draw(ring: &Twist, canvas: &mut Canvas, size: Size) {
    const POINTS: u8 = 48;
    // It stays longest near the eight.
    let twist = (ring.phase.mul_add(TAU, FRAC_PI_3)).sin().powi(3);
    let flat = 1.0 - twist.abs();
    let unit = size.width / 24.0;
    let mut path = PathBuilder::default();
    for point in 0..POINTS {
        let (up, along) = (f32::from(point) / f32::from(POINTS) * TAU).sin_cos();
        // The eight is wider and lower than the circle.
        let x = along * flat.mul_add(2.0, 8.0);
        let round = up * 8.0 * twist;
        let y = (up * along).mul_add(8.0 * flat, round);
        let place = Offset::new((x + 12.0) * unit, (y + 12.0) * unit);
        if point == 0 {
            path.move_to(place);
        } else {
            path.line_to(place);
        }
    }
    path.close();
    let line = stroke(ring.color, 2.0 * unit);
    canvas.draw_path(path.build().into(), &line, FillRule::NonZero);
}

impl From<MobiusLoop> for Widget {
    fn from(value: MobiusLoop) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let size = Size::new(value.size, value.size);
            let ring = Looping::new(Duration::from_secs(4), move |phase| {
                drawing(size, Twist { phase, color }, draw)
            })
            // An eight, for those who want no motion.
            .still(5.0 / 6.0);
            Semantics::new(ring)
                .role(SemanticRole::ProgressBar)
                .label(value.label.clone())
                .into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
