# Letter 3d swap

Text whose letters turn over like cubes when the pointer comes.

```sh
cargo incular add fancy/letter_3d_swap
```

- Works with incular 0.1.6
- Also adds: fancy/hovering, letters, theme

## Usage

```rust
use crate::ui::fancy::letter_3d_swap::Letter3dSwap;
use incular::prelude::*;

pub fn preview() -> Widget {
    Letter3dSwap::new("Turn me over").into()
}
```

## Examples

### To the side

```rust
use crate::ui::fancy::letter_3d_swap::Letter3dSwap;
use incular::prelude::*;

pub fn sideways() -> Widget {
    Letter3dSwap::new("Look around").sideways(true).into()
}
```

## ui/fancy/letter_3d_swap.rs

```rust
//! Text whose letters turn over like cubes when the pointer comes.

use super::{
    super::{
        letters::{Split, Stagger, count, lay_out, run, spoken},
        theme::Theme,
    },
    hovering::hovering,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::FRAC_PI_2, time::Duration};

#[derive(Clone, Debug)]
pub struct Letter3dSwap {
    text: String,
    size: f32,
    each: Duration,
    sideways: bool,
}

impl Letter3dSwap {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 36.0,
            each: Duration::from_millis(35),
            sideways: false,
        }
    }

    /// Defaults to 36.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long after its neighbour each letter starts. Defaults to 35 ms.
    #[must_use]
    pub const fn each(mut self, delay: Duration) -> Self {
        self.each = delay;
        self
    }

    /// Whether the letters turn to the side instead of up.
    #[must_use]
    pub const fn sideways(mut self, sideways: bool) -> Self {
        self.sideways = sideways;
        self
    }

    fn build(&self, theme: &Theme, changes: usize) -> Widget {
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.25);
        let stagger = Stagger {
            each: self.each,
            own: Duration::from_millis(500),
            count: count(&self.text, Split::Letters),
        };
        let (text, sideways) = (self.text.clone(), self.sideways);
        // Back again when the pointer leaves.
        let goal = if changes.is_multiple_of(2) { 0.0 } else { 1.0 };
        let drawn = run(goal, stagger.total(), move |phase| {
            lay_out(&text, Split::Letters, &style, |index, letter| {
                let turn = stagger.at(phase, index) * FRAC_PI_2;
                let side = |facing: f32, away: f32| {
                    let facing = facing.clamp(0.001, 1.0);
                    // Flat, as from far away: half a side is half a letter.
                    let (across, down) = if sideways {
                        (away / 2.0, 0.0)
                    } else {
                        (0.0, away / 2.0)
                    };
                    let (wide, high) = if sideways {
                        (facing, 1.0)
                    } else {
                        (1.0, facing)
                    };
                    let flat = Transform::scale_non_uniform(wide, high, letter.clone());
                    let moved = FractionalTranslation::new(Offset::new(across, down), flat);
                    Widget::from(Opacity::new(facing, moved))
                };
                let sides = [side(turn.cos(), -turn.sin()), side(turn.sin(), turn.cos())];
                Stack::new(sides).clip_behavior(Clip::None).into()
            })
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<Letter3dSwap> for Widget {
    fn from(value: Letter3dSwap) -> Self {
        Builder::new(move |context| {
            let (own, theme) = (value.clone(), Theme::of(context));
            hovering(move |changes| own.build(&theme, changes))
        })
        .into()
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
