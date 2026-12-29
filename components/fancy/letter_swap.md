# Letter swap

Text whose letters roll over one by one under the pointer.

```sh
cargo incular add fancy/letter_swap
```

- Works with incular 0.1.6
- Also adds: fancy/hovering, letters, theme

## Usage

```rust
use crate::ui::fancy::letter_swap::LetterSwap;
use incular::prelude::*;

pub fn preview() -> Widget {
    LetterSwap::new("Roll over me").into()
}
```

## Examples

### There and back

It returns when the pointer leaves.

```rust
use crate::ui::fancy::letter_swap::LetterSwap;
use incular::prelude::*;

pub fn ping_pong() -> Widget {
    LetterSwap::new("There and back").ping_pong().into()
}
```

### Downwards

```rust
use crate::ui::fancy::letter_swap::LetterSwap;
use incular::prelude::*;

pub fn downwards() -> Widget {
    LetterSwap::new("From above").downwards().into()
}
```

## ui/fancy/letter_swap.rs

```rust
//! Text whose letters roll over one by one under the pointer.

use super::{
    super::{
        letters::{Split, Stagger, count, lay_out, position, run, spoken},
        theme::Theme,
    },
    hovering::hovering,
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct LetterSwap {
    text: String,
    size: f32,
    ping_pong: bool,
    downwards: bool,
}

impl LetterSwap {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 32.0,
            ping_pong: false,
            downwards: false,
        }
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Rolls the letters back when the pointer leaves. Otherwise they roll
    /// once each time it comes.
    #[must_use]
    pub fn ping_pong(mut self) -> Self {
        self.ping_pong = true;
        self
    }

    /// Rolls down instead of up.
    #[must_use]
    pub fn downwards(mut self) -> Self {
        self.downwards = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let stagger = Stagger {
            each: Duration::from_millis(30),
            own: Duration::from_millis(400),
            count: count(&self.text, Split::Letters),
        };
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.25)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let value = self.clone();
        let rolling = hovering(move |changes| {
            let target = if value.ping_pong {
                changes % 2
            } else {
                changes.div_ceil(2)
            };
            let (value, style) = (value.clone(), style.clone());
            run(position(target), stagger.total(), move |rolls| {
                // A whole roll looks like none.
                let phase = rolls.fract();
                lay_out(&value.text, Split::Letters, &style, |index, letter| {
                    let part = stagger.at(phase, index);
                    let part = if value.downwards { -part } else { part };
                    let copy =
                        |place| FractionalTranslation::new(Offset::new(0.0, place), letter.clone());
                    let next = if value.downwards { -1.0 } else { 1.0 };
                    let copies = Stack::new([copy(-part), copy(next - part)]);
                    ClipRect::new(copies.clip_behavior(Clip::None)).into()
                })
            })
        });
        spoken(self.text.clone(), rolling)
    }
}

impl From<LetterSwap> for Widget {
    fn from(value: LetterSwap) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
