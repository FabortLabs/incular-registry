# Flow field

Lines that follow a slow current.

```sh
cargo incular add kokonutui/flow_field
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::kokonutui::flow_field::FlowField;
use incular::prelude::*;

pub fn preview() -> Widget {
    field(FlowField::new())
}

fn field(field: FlowField) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(field)
        .into()
}
```

## Examples

### Colour and number

```rust
use crate::ui::{kokonutui::flow_field::FlowField, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    field(FlowField::new().color(hex(0x0006_b6d4)).lines(420))
}

fn field(field: FlowField) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(field)
        .into()
}
```

## ui/kokonutui/flow_field.rs

```rust
//! Lines that follow a slow current.

use super::super::{
    drawing::{fade, filling, scatter, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, time::Duration};

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug)]
pub struct FlowField {
    color: Option<Color>,
    lines: u16,
    period: Duration,
}

impl FlowField {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: None,
            lines: 220,
            period: Duration::from_secs(16),
        }
    }

    /// Defaults to the colour of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How many there are. Defaults to 220.
    #[must_use]
    pub const fn lines(mut self, lines: u16) -> Self {
        self.lines = lines;
        self
    }

    /// How long the current takes to come round. Defaults to 16 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl Default for FlowField {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq)]
struct Flow {
    color: Color,
    lines: u16,
    phase: f32,
}

/// Where the current goes at a place, as an angle.
fn current(at: Offset, phase: f32) -> f32 {
    let turn = phase * TAU;
    let one = at.x.mul_add(0.011, turn).sin();
    let two = at.y.mul_add(0.014, -turn).cos();
    let three = (at.x + at.y).mul_add(0.006, turn).sin();
    (one + two + three) * 1.1
}

fn draw(flow: &Flow, canvas: &mut Canvas, size: Size) {
    const STEPS: u8 = 14;
    const STEP: f32 = 5.0;
    for line in 0..flow.lines {
        let random = |salt: u16| scatter(line.wrapping_mul(37) ^ salt);
        let mut at = Offset::new(random(0x11) * size.width, random(0x2e) * size.height);
        // Each runs along its way several times in a period.
        let head = flow.phase.mul_add(6.0, random(0x47)).fract();
        for step in 0..STEPS {
            let along = f32::from(step) / f32::from(STEPS);
            let angle = current(at, flow.phase);
            let next = Offset::new(
                angle.cos().mul_add(STEP, at.x),
                angle.sin().mul_add(STEP, at.y),
            );
            // Bright at the head, and fainter behind it.
            let behind = head.mul_add(1.6, -along);
            let light = if (0.0..0.6).contains(&behind) {
                1.0 - behind / 0.6
            } else {
                0.0
            };
            let paint = stroke(fade(flow.color, light.mul_add(0.55, 0.07)), 1.2);
            canvas.draw_line(at, next, &paint);
            at = next;
        }
    }
}

impl From<FlowField> for Widget {
    fn from(value: FlowField) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let lines = value.lines;
            let flow = Looping::new(value.period, move |phase| {
                filling(
                    Flow {
                        color,
                        lines,
                        phase,
                    },
                    draw,
                )
            });
            IgnorePointer::new(ExcludeSemantics::new(ClipRect::new(flow))).into()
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
