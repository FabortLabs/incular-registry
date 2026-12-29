# Number ticker

A number that counts to its value.

```sh
cargo incular add magicui/number_ticker
```

- Works with incular 0.1.6
- Also adds: figures, motion, theme

## Usage

```rust
use crate::ui::magicui::number_ticker::NumberTicker;
use incular::prelude::*;

pub fn preview() -> Widget {
    NumberTicker::new(12_480.0).size(56.0).into()
}
```

## Examples

### Decimals and a unit

```rust
use crate::ui::magicui::number_ticker::NumberTicker;
use incular::prelude::*;

pub fn decimals() -> Widget {
    NumberTicker::new(98.6)
        .decimals(1)
        .suffix("% uptime")
        .into()
}
```

### Counting down

```rust
use crate::ui::magicui::number_ticker::NumberTicker;
use incular::prelude::*;

pub fn down() -> Widget {
    NumberTicker::new(0.0).start(100.0).into()
}
```

## ui/magicui/number_ticker.rs

```rust
//! A number that counts to its value.

use super::super::{figures::grouped, motion::glide, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct NumberTicker {
    value: f64,
    start: f64,
    decimals: usize,
    prefix: String,
    suffix: String,
    size: f32,
}

impl NumberTicker {
    #[must_use]
    pub fn new(value: f64) -> Self {
        Self {
            value,
            start: 0.0,
            decimals: 0,
            prefix: String::new(),
            suffix: String::new(),
            size: 32.0,
        }
    }

    /// Where the count begins. Above the value, it counts down.
    #[must_use]
    pub fn start(mut self, start: f64) -> Self {
        self.start = start;
        self
    }

    #[must_use]
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Text before the number, such as a currency sign.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number, such as a unit.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn text(&self, value: f64) -> String {
        let number = grouped(value, self.decimals);
        format!("{}{number}{}", self.prefix, self.suffix)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::SEMI_BOLD)
            .font_features("\"tnum\"")
            .color(theme.foreground);
        let drawn = self.clone();
        let counting = glide(
            self.start,
            self.value,
            Duration::from_millis(1500),
            move |value| {
                Text::new(drawn.text(value))
                    .style(style.clone())
                    .max_lines(Some(1))
                    .into()
            },
        );
        // Only the final value is read out.
        Semantics::new(ExcludeSemantics::new(counting))
            .label(self.text(self.value))
            .into()
    }
}

impl From<NumberTicker> for Widget {
    fn from(value: NumberTicker) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
