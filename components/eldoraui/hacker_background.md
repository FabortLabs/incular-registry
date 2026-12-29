# Hacker background

Columns of signs that rain down a dark screen.

```sh
cargo incular add eldoraui/hacker_background
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::eldoraui::hacker_background::HackerBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    screen(HackerBackground::new())
}

fn screen(rain: HackerBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(rain)
        .into()
}
```

## Examples

### Colour and size

```rust
use crate::ui::{eldoraui::hacker_background::HackerBackground, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    screen(HackerBackground::new().color(hex(0x0038_bdf8)).size(20.0))
}

fn screen(rain: HackerBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(rain)
        .into()
}
```

## ui/eldoraui/hacker_background.rs

```rust
//! Columns of signs that rain down a dark screen.

use super::super::{
    drawing::{fade, scatter},
    motion::Looping,
    theme::hex,
};
use incular::{config::Clip, prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug)]
pub struct HackerBackground {
    color: Color,
    size: f32,
    period: Duration,
}

impl HackerBackground {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: hex(0x0022_c55e),
            size: 14.0,
            period: Duration::from_secs(12),
        }
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// The size of the signs. Defaults to 14.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long the slowest column takes to fall. Defaults to 12 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The signs of a column from its head up, brightest first.
    fn column(self, number: u16) -> Widget {
        const SIGNS: &[u8] = b"0123456789ABCDEFXZ<>+*=:$#";
        let signs = (0..TAIL).map(|row| {
            let count = u16::try_from(SIGNS.len()).unwrap_or(1);
            let pick = scatter(number.wrapping_mul(97) ^ row.wrapping_mul(31));
            let sign = (0..count).find(|sign| f32::from(*sign + 1) >= pick * f32::from(count));
            let sign = SIGNS[usize::from(sign.unwrap_or_default())];
            let light = f32::from(row + 1) / f32::from(TAIL);
            let color = if row + 1 == TAIL {
                Color::WHITE
            } else {
                fade(self.color, light * light)
            };
            Text::new(char::from(sign).to_string()).style(
                TextStyle::new()
                    .font_size(self.size)
                    .line_height_absolute(self.size * 1.2)
                    .color(color),
            )
        });
        Column::new(signs).main_axis_size(MainAxisSize::Min).into()
    }

    fn rain(self, room: Size) -> Widget {
        let step = self.size * 1.3;
        let count = (0_u16..200)
            .take_while(|column| f32::from(*column) * step < room.width)
            .count();
        let columns: Vec<Widget> = (0_u16..).take(count).map(|at| self.column(at)).collect();
        let tail = f32::from(TAIL) * self.size * 1.2;
        let rain = Looping::new(self.period, move |phase| {
            let columns = (0_u16..).zip(&columns).map(|(at, column)| {
                // Whole rounds in a period, so that nothing jumps.
                let rounds = if scatter(at ^ 0x2a) > 0.6 { 3.0 } else { 2.0 };
                let along = phase.mul_add(rounds, scatter(at ^ 0x55)).fract();
                Positioned::new(column.clone())
                    .left(f32::from(at) * step)
                    .top(along.mul_add(room.height + tail, -tail))
            });
            Stack::new(columns).clip_behavior(Clip::HardEdge).into()
        });
        Container::new().color(hex(0x0002_0a04)).child(rain).into()
    }
}

/// How many signs a column has.
const TAIL: u16 = 14;

impl Default for HackerBackground {
    fn default() -> Self {
        Self::new()
    }
}

impl From<HackerBackground> for Widget {
    fn from(value: HackerBackground) -> Self {
        let rain = LayoutBuilder::new(move |_, room| {
            value.rain(Size::new(room.max_width(), room.max_height()))
        });
        IgnorePointer::new(ExcludeSemantics::new(rain)).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
