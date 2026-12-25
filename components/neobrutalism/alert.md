# Alert

An outlined message with a hard shadow.

```sh
cargo incular add neobrutalism/alert
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::alert::Alert;
use incular::prelude::*;

pub fn preview() -> Widget {
    Alert::new("Heads up!", "You can add components to your app.").into()
}
```

## Examples

### Destructive

```rust
use crate::ui::neobrutalism::alert::Alert;
use incular::prelude::*;

pub fn destructive() -> Widget {
    Alert::new("Something broke", "The upload stopped half way.")
        .destructive()
        .into()
}
```

## ui/neobrutalism/alert.rs

```rust
//! An outlined message with a hard shadow.

use super::{
    super::theme::Theme,
    brutal::{Brutal, SHADOW},
};
use incular::prelude::*;

#[derive(Clone, Debug)]
pub struct Alert {
    title: String,
    description: String,
    destructive: bool,
}

impl Alert {
    #[must_use]
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            destructive: false,
        }
    }

    /// White on black, for bad news.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

impl From<Alert> for Widget {
    fn from(value: Alert) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let brutal = Brutal::of(&theme);
            let (fill, text) = if value.destructive {
                (Color::BLACK, Color::WHITE)
            } else {
                (brutal.main, brutal.main_foreground)
            };
            let content = Column::new([
                Text::new(value.title.clone())
                    .style(Theme::label(text).font_weight(FontWeight::BOLD)),
                Text::new(value.description.clone()).style(Theme::text(text)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            let alert = Container::new()
                .padding(EdgeInsets::symmetric(16.0, 12.0))
                .decoration(brutal.decoration(fill, SHADOW))
                .child(content);
            Semantics::new(alert)
                .role(SemanticRole::Alert)
                .container(true)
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
