# Wavy text

Text whose letters rise and sink like a wave.

```sh
cargo incular add eldoraui/wavy_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::eldoraui::wavy_text::WavyText;
use incular::prelude::*;

pub fn preview() -> Widget {
    WavyText::new("High tide").into()
}
```

## Examples

### Rough sea

```rust
use crate::ui::eldoraui::wavy_text::WavyText;
use incular::prelude::*;
use std::time::Duration;

pub fn rough() -> Widget {
    WavyText::new("Rough sea")
        .height(16.0)
        .period(Duration::from_secs(1))
        .into()
}
```

## ui/eldoraui/wavy_text.rs

```rust
//! Text whose letters rise and sink like a wave.

use super::super::{
    letters::{Split, lay_out, position, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

#[derive(Clone, Debug)]
pub struct WavyText {
    text: String,
    size: f32,
    height: f32,
    period: Duration,
}

impl WavyText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            height: 8.0,
            period: Duration::from_secs(2),
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How far a letter moves up and down. Defaults to 8.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// How long a letter takes to come back. Defaults to 2 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.25);
        let (text, height) = (self.text.clone(), self.height);
        let drawn = Looping::new(self.period, move |phase| {
            lay_out(&text, Split::Letters, &style, |index, letter| {
                let wave = position(index).mul_add(-0.08, phase) * TAU;
                Transform::translation(Offset::new(0.0, wave.sin() * height), letter).into()
            })
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<WavyText> for Widget {
    fn from(value: WavyText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
