# Squiggle arrow

A hand-drawn arrow that points at something.

```sh
cargo incular add cult/squiggle_arrow
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::cult::squiggle_arrow::{SquiggleArrow, Toward};
use incular::prelude::*;

pub fn preview() -> Widget {
    SquiggleArrow::new(Toward::Right).into()
}
```

## Examples

### Bouncy

```rust
use crate::ui::cult::squiggle_arrow::{Squiggle, SquiggleArrow, Toward};
use incular::prelude::*;

pub fn bouncy() -> Widget {
    SquiggleArrow::new(Toward::Right)
        .squiggle(Squiggle::Bouncy)
        .into()
}
```

### Smooth

```rust
use crate::ui::cult::squiggle_arrow::{Squiggle, SquiggleArrow, Toward};
use incular::prelude::*;

pub fn smooth() -> Widget {
    SquiggleArrow::new(Toward::Right)
        .squiggle(Squiggle::Smooth)
        .into()
}
```

### Directions

```rust
use crate::ui::cult::squiggle_arrow::{SquiggleArrow, Toward};
use incular::prelude::*;

pub fn directions() -> Widget {
    Row::new([Toward::Left, Toward::Up, Toward::Down].map(SquiggleArrow::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(24.0)
        .into()
}
```

## ui/cult/squiggle_arrow.rs

```rust
//! A hand-drawn arrow that points at something.

use super::super::{
    drawing::{drawing, stroke},
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Toward {
    #[default]
    Right,
    Left,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Squiggle {
    #[default]
    Wavy,
    Bouncy,
    Smooth,
}

/// A curve: the point it bends towards and the point it ends at.
type Bend = [(f32, f32); 2];

impl Squiggle {
    /// On a sheet of 200 by 100.
    const fn bends(self) -> &'static [Bend] {
        match self {
            Self::Wavy => &[
                [(35.0, 35.0), (55.0, 48.0)],
                [(75.0, 61.0), (95.0, 52.0)],
                [(115.0, 43.0), (135.0, 50.0)],
                [(145.0, 54.0), (155.0, 48.0)],
            ],
            Self::Bouncy => &[
                [(45.0, 32.0), (65.0, 50.0)],
                [(85.0, 68.0), (105.0, 50.0)],
                [(125.0, 32.0), (145.0, 50.0)],
                [(152.0, 54.0), (158.0, 50.0)],
            ],
            Self::Smooth => &[
                [(60.0, 38.0), (100.0, 48.0)],
                [(135.0, 56.0), (158.0, 50.0)],
            ],
        }
    }
}

/// It is decoration: assistive technology skips it.
#[derive(Clone, Copy, Debug)]
pub struct SquiggleArrow {
    toward: Toward,
    squiggle: Squiggle,
    length: f32,
    color: Option<Color>,
}

impl SquiggleArrow {
    #[must_use]
    pub const fn new(toward: Toward) -> Self {
        Self {
            toward,
            squiggle: Squiggle::Wavy,
            length: 160.0,
            color: None,
        }
    }

    #[must_use]
    pub const fn squiggle(mut self, squiggle: Squiggle) -> Self {
        self.squiggle = squiggle;
        self
    }

    /// From end to end. Defaults to 160.
    #[must_use]
    pub const fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    /// Defaults to the text colour.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    fn build(self, theme: &Theme) -> Widget {
        let across = self.length * 0.3;
        let size = match self.toward {
            Toward::Left | Toward::Right => Size::new(self.length, across),
            Toward::Up | Toward::Down => Size::new(across, self.length),
        };
        let arrow = Arrow {
            toward: self.toward,
            squiggle: self.squiggle,
            length: self.length,
            color: self.color.unwrap_or(theme.foreground),
        };
        drawing(size, arrow, draw)
    }
}

#[derive(PartialEq)]
struct Arrow {
    toward: Toward,
    squiggle: Squiggle,
    length: f32,
    color: Color,
}

fn draw(arrow: &Arrow, canvas: &mut Canvas, size: Size) {
    const START: (f32, f32) = (15.0, 50.0);
    /// From the start to the end of the longest one.
    const REACH: f32 = 146.0;
    let unit = arrow.length / REACH;
    // Right on the sheet is `toward` on the canvas.
    let at = |(x, y): (f32, f32)| {
        let (along, aside) = ((x - START.0) * unit, (y - START.1) * unit);
        let middle = Offset::new(size.width / 2.0, size.height / 2.0);
        match arrow.toward {
            Toward::Right => Offset::new(along, middle.y + aside),
            Toward::Left => Offset::new(size.width - along, middle.y - aside),
            Toward::Down => Offset::new(middle.x - aside, along),
            Toward::Up => Offset::new(middle.x + aside, size.height - along),
        }
    };
    let mut path = Path::builder();
    path.move_to(at(START));
    let bends = arrow.squiggle.bends();
    for [bend, end] in bends {
        path.quadratic_to(at(*bend), at(*end));
    }
    if let Some([_, tip]) = bends.last() {
        for (back, aside) in [(12.0, -7.0), (11.0, 8.0)] {
            path.move_to(at(*tip));
            path.line_to(at((tip.0 - back, tip.1 + aside)));
        }
    }
    canvas.draw_path(
        path.build().into(),
        &stroke(arrow.color, 2.5),
        FillRule::NonZero,
    );
}

impl From<SquiggleArrow> for Widget {
    fn from(value: SquiggleArrow) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
