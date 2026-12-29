# Breathing text

Text whose letters grow bold and thin again, one after the other.

```sh
cargo incular add fancy/breathing_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::fancy::breathing_text::BreathingText;
use incular::prelude::*;

pub fn preview() -> Widget {
    BreathingText::new("In and out").into()
}
```

## Examples

### All together

```rust
use crate::ui::fancy::breathing_text::BreathingText;
use incular::prelude::*;
use std::time::Duration;

pub fn together() -> Widget {
    BreathingText::new("All at once")
        .delay(0.0)
        .period(Duration::from_secs(4))
        .into()
}
```

## ui/fancy/breathing_text.rs

```rust
//! Text whose letters grow bold and thin again, one after the other.

use super::super::{
    letters::{letters, position, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
};
use std::{f32::consts::TAU, time::Duration};

/// It needs a font with all weights, such as a variable one.
#[derive(Clone, Debug)]
pub struct BreathingText {
    text: String,
    size: f32,
    delay: f32,
    period: Duration,
}

impl BreathingText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            delay: 0.06,
            period: Duration::from_secs(2),
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How far each letter is behind the one before, as a part of a breath.
    /// With 0, all breathe together. Defaults to 0.06.
    #[must_use]
    pub const fn delay(mut self, part: f32) -> Self {
        self.delay = part;
        self
    }

    /// How long a breath is. Defaults to 2 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.3)
            .color(theme.foreground);
        let (letters, delay) = (letters(&self.text), self.delay);
        let drawn = Looping::new(self.period, move |phase| {
            let spans = letters.iter().enumerate().map(|(index, letter)| {
                let breath = position(index).mul_add(-delay, phase) * TAU;
                let weight = breath.sin().mul_add(0.5, 0.5);
                let weight = FontWeight::W300.lerp(&FontWeight::W800, weight);
                TextSpan::new(letter.clone()).style(style.clone().font_weight(weight))
            });
            RichText::new(TextSpan::empty().style(style.clone()).children(spans))
                .align(TextAlign::Center)
                .into()
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<BreathingText> for Widget {
    fn from(value: BreathingText) -> Self {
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
