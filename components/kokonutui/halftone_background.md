# Halftone background

A soft light printed in dots, that wanders about.

```sh
cargo incular add kokonutui/halftone_background
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::kokonutui::halftone_background::HalftoneBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    print(HalftoneBackground::new())
}

fn print(print: HalftoneBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(print)
        .into()
}
```

## Examples

### Colour and gap

```rust
use crate::ui::{kokonutui::halftone_background::HalftoneBackground, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    print(HalftoneBackground::new().color(hex(0x00f4_3f5e)).gap(7.0))
}

fn print(print: HalftoneBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(print)
        .into()
}
```

## ui/kokonutui/halftone_background.rs

```rust
//! A soft light printed in dots, that wanders about.

use super::super::{
    drawing::{filling, middles, square},
    motion::Looping,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug)]
pub struct HalftoneBackground {
    color: Option<Color>,
    gap: f32,
    period: Duration,
}

impl HalftoneBackground {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: None,
            gap: 10.0,
            period: Duration::from_secs(14),
        }
    }

    /// Defaults to the main colour.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The space between the dots. Defaults to 10.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How long the lights take to come back. Defaults to 14 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl Default for HalftoneBackground {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq)]
struct Print {
    color: Color,
    gap: f32,
    phase: f32,
}

fn draw(print: &Print, canvas: &mut Canvas, size: Size) {
    let turn = print.phase * TAU;
    // Three lights, each on its own way.
    let lights = [(1.0, 0.0, 0.55), (-1.0, 2.1, 0.45), (2.0, 4.2, 0.4)].map(
        |(speed, start, reach): (f32, f32, f32)| {
            let at = turn.mul_add(speed, start);
            let place = Offset::new(
                at.cos().mul_add(0.38, 0.5) * size.width,
                (at * 2.0).sin().mul_add(0.36, 0.5) * size.height,
            );
            (place, reach * size.width.min(size.height * 2.0))
        },
    );
    let gap = print.gap.max(4.0);
    let paint = Paint::new().color(print.color);
    for (row, y) in middles(size.height, gap * 0.866).enumerate() {
        // Every other row is moved, as in print.
        let moved = if row % 2 == 0 { 0.0 } else { gap / 2.0 };
        for x in middles(size.width, gap).map(|x| x + moved) {
            let light = |(place, reach): &(Offset, f32)| {
                let away = (x - place.x).hypot(y - place.y) / reach;
                (1.0 - away).max(0.0).powi(2)
            };
            let light = lights.iter().map(light).sum::<f32>().min(1.0);
            let radius = light.sqrt() * gap * 0.55;
            if radius > 0.3 {
                canvas.draw_oval(square(Offset::new(x, y), radius), &paint);
            }
        }
    }
}

impl From<HalftoneBackground> for Widget {
    fn from(value: HalftoneBackground) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).primary);
            let gap = value.gap;
            let print = Looping::new(value.period, move |phase| {
                filling(Print { color, gap, phase }, draw)
            });
            IgnorePointer::new(ExcludeSemantics::new(print)).into()
        })
        .into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
