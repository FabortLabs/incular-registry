# Scramble hover

Text that turns into a jumble under the pointer and settles again.

```sh
cargo incular add fancy/scramble_hover
```

- Works with incular 0.1.6
- Also adds: fancy/hovering, letters, motion, theme

## Usage

```rust
use crate::ui::fancy::scramble_hover::ScrambleHover;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScrambleHover::new("Hover to encrypt").into()
}
```

## ui/fancy/scramble_hover.rs

```rust
//! Text that turns into a jumble under the pointer and settles again.

use super::{
    super::{
        letters::{JUMBLE, position, run, scrambled, spoken},
        motion::step,
        theme::Theme,
    },
    hovering::hovering,
};
use incular::prelude::*;
use std::time::Duration;

/// Assistive technology always hears the text itself.
#[derive(Clone, Debug)]
pub struct ScrambleHover {
    text: String,
    duration: Duration,
    jumble: String,
    size: f32,
}

impl ScrambleHover {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            duration: Duration::from_millis(700),
            jumble: JUMBLE.into(),
            size: 24.0,
        }
    }

    /// How long until the text has settled.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.max(Duration::from_millis(1));
        self
    }

    /// The characters of the jumble.
    #[must_use]
    pub fn jumble(mut self, characters: impl Into<String>) -> Self {
        self.jumble = characters.into();
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let value = self.clone();
        let hovered = hovering(move |changes| {
            let (value, style) = (value.clone(), style.clone());
            let visits = position(changes.div_ceil(2));
            run(visits, value.duration, move |shown| {
                let phase = shown.fract();
                let settled = if phase > 0.0 { phase } else { 1.0 };
                let jumbles = usize::try_from(value.duration.as_millis() / 50).unwrap_or(1);
                let (turn, _) = step(phase, jumbles.max(1));
                Text::new(scrambled(&value.text, &value.jumble, settled, turn))
                    .style(style.clone())
                    .into()
            })
        });
        spoken(self.text.clone(), hovered)
    }
}

impl From<ScrambleHover> for Widget {
    fn from(value: ScrambleHover) -> Self {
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
