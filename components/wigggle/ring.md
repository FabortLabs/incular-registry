# Ring

A ring that fills up around a number, such as what is left of a budget.

```sh
cargo incular add wigggle/ring
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::ring::Ring;
use incular::prelude::*;

pub fn preview() -> Widget {
    Ring::new("20 days left", 0.59, "€1,240", "left").into()
}
```

## ui/wigggle/ring.rs

```rust
//! A ring that fills up around a number, such as what is left of a budget.

use super::{
    super::{
        drawing::{center, drawing, square, stroke},
        motion::glide,
        theme::Theme,
    },
    tile::{Shape, digits, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct Ring {
    label: String,
    fraction: f32,
    headline: String,
    note: String,
}

impl Ring {
    /// `fraction` is how full the ring is, from 0 to 1. `headline` and
    /// `note` stand in the middle, and `label` below.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        fraction: f32,
        headline: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            fraction: if fraction.is_nan() {
                0.0
            } else {
                fraction.clamp(0.0, 1.0)
            },
            headline: headline.into(),
            note: note.into(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const RING: f32 = 112.0;
        let colors = [theme.primary, theme.muted];
        let ring = glide(
            0.0,
            self.fraction,
            Duration::from_millis(900),
            move |fraction| drawing(Size::new(RING, RING), Arc { fraction, colors }, draw),
        );
        let text = Column::new([
            line(&self.headline, digits(theme.card_foreground, 20.0)),
            line(&self.note, Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let ring = Stack::new([ring, text.into()]).alignment(Alignment::CENTER);
        let content = Column::new([
            Widget::from(ring),
            line(&self.label, Theme::small(theme.muted_foreground)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Square, content)))
            .role(SemanticRole::Meter)
            .label(self.label.clone())
            .value(format!("{} {}", self.headline, self.note))
            .numeric_range(0.0, 1.0)
            .numeric_value(self.fraction.into())
            .into()
    }
}

#[derive(PartialEq)]
struct Arc {
    fraction: f32,
    /// The filled part, then the rest.
    colors: [Color; 2],
}

fn draw(arc: &Arc, canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 10.0;
    let oval = square(center(size), (size.width - WIDTH) / 2.0);
    for (part, color) in [(1.0, arc.colors[1]), (arc.fraction, arc.colors[0])] {
        if part > 0.0 {
            canvas.draw_arc(oval, -FRAC_PI_2, part * TAU, false, &stroke(color, WIDTH));
        }
    }
}

impl From<Ring> for Widget {
    fn from(value: Ring) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
