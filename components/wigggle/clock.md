# Clock

A clock with hands.

```sh
cargo incular add wigggle/clock
```

- Works with incular 0.1.6
- Also adds: drawing, theme, wigggle/tile, wigggle/time

## Usage

```rust
use crate::ui::{now::now, wigggle::{clock::Clock, time::Time}};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| Clock::new("Time here", Time::from_seconds(now.local())).into())
}
```

## Examples

### Numbers

```rust
use crate::ui::{
    now::now,
    wigggle::{
        clock::{Clock, Dial},
        time::Time,
    },
};
use incular::prelude::*;

pub fn numbers() -> Widget {
    now(|now| {
        Clock::new("Time here", Time::from_seconds(now.local()))
            .dial(Dial::Numbers)
            .into()
    })
}
```

### Roman numbers

```rust
use crate::ui::{
    now::now,
    wigggle::{
        clock::{Clock, Dial},
        time::Time,
    },
};
use incular::prelude::*;

pub fn roman() -> Widget {
    now(|now| {
        Clock::new("Time here", Time::from_seconds(now.local()))
            .dial(Dial::Roman)
            .into()
    })
}
```

## ui/wigggle/clock.rs

```rust
//! A clock with hands.

use super::{
    super::{
        drawing::{center, drawing, stroke},
        theme::Theme,
    },
    tile::{HEIGHT, Shape, tile},
    time::Time,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::f32::consts::TAU;

/// What stands around the dial.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Dial {
    #[default]
    Ticks,
    Numbers,
    Roman,
}

const DIAL: f32 = HEIGHT - 34.0;

/// Rebuild it every second with the new time.
#[derive(Clone, Debug)]
pub struct Clock {
    label: String,
    time: Time,
    dial: Dial,
}

impl Clock {
    /// `label` says whose time it is, such as a city.
    #[must_use]
    pub fn new(label: impl Into<String>, time: Time) -> Self {
        Self {
            label: label.into(),
            time,
            dial: Dial::default(),
        }
    }

    #[must_use]
    pub const fn dial(mut self, dial: Dial) -> Self {
        self.dial = dial;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let face = Face {
            hands: self.time.hands(),
            ticks: self.dial == Dial::Ticks,
            colors: [
                theme.card_foreground,
                theme.muted_foreground,
                theme.destructive,
            ],
        };
        let mut layers = vec![drawing(Size::new(DIAL, DIAL), face, draw)];
        if self.dial != Dial::Ticks {
            layers.extend((1..=12).map(|hour| numeral(theme, self.dial, hour)));
        }
        let clock = SizedBox::new()
            .width(DIAL)
            .height(DIAL)
            .child(Stack::new(layers));
        Semantics::new(ExcludeSemantics::new(tile(
            theme,
            Shape::Square,
            Center::new(clock),
        )))
        .role(SemanticRole::Image)
        .label(self.label.clone())
        .value(self.time.hours_24())
        .into()
    }
}

fn numeral(theme: &Theme, dial: Dial, hour: u8) -> Widget {
    const ROMAN: [&str; 12] = [
        "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
    ];
    const BOX: Size = Size {
        width: 28.0,
        height: 18.0,
    };
    let text = if dial == Dial::Roman {
        ROMAN[usize::from(hour - 1)].to_owned()
    } else {
        hour.to_string()
    };
    let place = around(
        Offset::new(DIAL / 2.0, DIAL / 2.0),
        DIAL / 2.0 - 9.0,
        f32::from(hour) / 12.0,
    );
    let text = Text::new(text)
        .style(Theme::small(theme.card_foreground).line_height_multiplier(1.5))
        .align(TextAlign::Center);
    Positioned::new(text)
        .left(place.x - BOX.width / 2.0)
        .top(place.y - BOX.height / 2.0)
        .width(BOX.width)
        .height(BOX.height)
        .into()
}

/// The point `turn` of the way around a circle, clockwise from the top.
fn around(center: Offset, radius: f32, turn: f32) -> Offset {
    let (sin, cos) = (turn * TAU).sin_cos();
    Offset::new(
        radius.mul_add(sin, center.x),
        radius.mul_add(-cos, center.y),
    )
}

#[derive(PartialEq)]
struct Face {
    hands: [f32; 3],
    ticks: bool,
    /// Of the hour, minute and second hands.
    colors: [Color; 3],
}

fn draw(face: &Face, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let radius = size.width / 2.0;
    if face.ticks {
        for index in 0..12_u8 {
            let turn = f32::from(index) / 12.0;
            let (length, width, color) = if index % 3 == 0 {
                (12.0, 3.0, face.colors[0])
            } else {
                (8.0, 2.0, face.colors[1])
            };
            canvas.draw_line(
                around(middle, radius - 2.0, turn),
                around(middle, radius - 2.0 - length, turn),
                &stroke(color, width),
            );
        }
    }
    let hands = face.hands.into_iter().zip(face.colors);
    for ((turn, color), (length, width)) in hands.zip([(0.46, 5.0), (0.68, 4.0), (0.72, 1.5)]) {
        canvas.draw_line(
            middle,
            around(middle, radius * length, turn),
            &stroke(color, width),
        );
    }
    canvas.draw_circle(middle, 5.0, &Paint::new().color(face.colors[0]));
}

impl From<Clock> for Widget {
    fn from(value: Clock) -> Self {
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
