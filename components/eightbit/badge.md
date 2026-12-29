# Badge

A blocky label for a level, a rank or a count.

```sh
cargo incular add eightbit/badge
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("LVL 42").into()
}
```

## Examples

### Colours

```rust
use crate::ui::eightbit::badge::Badge;
use incular::prelude::*;

pub fn colors() -> Widget {
    Badge::new("BOSS")
        .colors(Color::rgba(185, 28, 28, 255), Color::WHITE)
        .into()
}
```

## ui/eightbit/badge.rs

```rust
//! A blocky label for a level, a rank or a count.

use super::{
    super::theme::Theme,
    pixel::{frame, lettering},
};
use incular::prelude::*;

#[derive(Clone, Debug)]
pub struct Badge {
    label: String,
    colors: Option<[Color; 2]>,
}

impl Badge {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            colors: None,
        }
    }

    /// The colours of the box and its text, which must contrast.
    #[must_use]
    pub fn colors(mut self, fill: Color, text: Color) -> Self {
        self.colors = Some([fill, text]);
        self
    }
}

impl From<Badge> for Widget {
    fn from(value: Badge) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let [fill, text] = value
                .colors
                .unwrap_or([theme.primary, theme.primary_foreground]);
            let label = Text::new(value.label.clone())
                .style(lettering(text, 11.0))
                .max_lines(Some(1));
            frame(
                Container::new()
                    .color(fill)
                    .padding(EdgeInsets::symmetric(6.0, 2.0))
                    .child(label),
                fill,
                fill,
            )
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
