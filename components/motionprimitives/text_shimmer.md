# Text shimmer

Muted text with a light that passes over it, for work in progress.

```sh
cargo incular add motionprimitives/text_shimmer
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::motionprimitives::text_shimmer::TextShimmer;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextShimmer::new("Reading your documents...").into()
}
```

## ui/motionprimitives/text_shimmer.rs

```rust
//! Muted text with a light that passes over it, for work in progress.

use super::super::{letters::shimmer, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct TextShimmer {
    text: String,
    period: Duration,
    style: Option<TextStyle>,
}

impl TextShimmer {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            period: Duration::from_secs(2),
            style: None,
        }
    }

    /// How long the light takes to pass.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The style of the text, colour included. The default is a muted label.
    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<TextShimmer> for Widget {
    fn from(value: TextShimmer) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let style = value.style.clone();
            let style = style.unwrap_or_else(|| Theme::label(theme.muted_foreground));
            // Lighter than muted text on dark, darker on light.
            shimmer(&value.text, &style, theme.foreground, value.period)
        })
        .into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
