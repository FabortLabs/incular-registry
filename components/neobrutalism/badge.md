# Badge

An outlined label.

```sh
cargo incular add neobrutalism/badge
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("New").into()
}
```

## Examples

### Neutral

```rust
use crate::ui::neobrutalism::badge::Badge;
use incular::prelude::*;

pub fn neutral() -> Widget {
    Badge::new("Draft").neutral().into()
}
```

## ui/neobrutalism/badge.rs

```rust
//! An outlined label.

use super::{super::theme::Theme, brutal::Brutal};
use incular::prelude::*;

#[derive(Clone, Debug)]
pub struct Badge {
    label: String,
    neutral: bool,
}

impl Badge {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            neutral: false,
        }
    }

    /// Uses the colour of the page.
    #[must_use]
    pub fn neutral(mut self) -> Self {
        self.neutral = true;
        self
    }
}

impl From<Badge> for Widget {
    fn from(value: Badge) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let brutal = Brutal::of(&theme);
            let (fill, text) = if value.neutral {
                (theme.background, theme.foreground)
            } else {
                (brutal.main, brutal.main_foreground)
            };
            Container::new()
                .padding(EdgeInsets::symmetric(10.0, 2.0))
                .decoration(brutal.decoration(fill, 0.0))
                .child(
                    Text::new(value.label.clone())
                        .style(Theme::small(text).font_weight(FontWeight::MEDIUM))
                        .max_lines(Some(1)),
                )
                .into()
        })
        .into()
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
