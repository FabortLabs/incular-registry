# Input

A blocky text field.

```sh
cargo incular add eightbit/input
```

- Works with incular 0.1.6
- Also adds: bare_input, eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    Input::new("Name", TextEditingController::new())
        .placeholder("Your name, hero")
        .into()
}
```

## Examples

### Several lines

```rust
use crate::ui::eightbit::input::Input;
use incular::prelude::*;

pub fn lines() -> Widget {
    let text = TextEditingController::with_text("Day 12.\nThe barrel was empty.");
    Input::new("Diary", text).lines(3, 6).into()
}
```

### Disabled

```rust
use crate::ui::eightbit::input::Input;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Input::new("Name", TextEditingController::new())
        .placeholder("Locked")
        .enabled(false)
        .into()
}
```

## ui/eightbit/input.rs

```rust
//! A blocky text field.

use super::{
    super::{bare_input::BareInput, theme::Theme},
    pixel::{frame, lettering},
};
use incular::prelude::*;
use std::rc::Rc;

/// The text is in a controller you own.
#[derive(Clone)]
pub struct Input {
    label: String,
    controller: TextEditingController,
    placeholder: String,
    enabled: bool,
    lines: Option<(usize, usize)>,
    on_submit: Option<Rc<dyn Fn(String)>>,
}

impl Input {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, controller: TextEditingController) -> Self {
        Self {
            label: label.into(),
            controller,
            placeholder: String::new(),
            enabled: true,
            lines: None,
            on_submit: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Takes several lines, growing from `min` to `max` before it scrolls.
    #[must_use]
    pub fn lines(mut self, min: usize, max: usize) -> Self {
        self.lines = Some((min, max));
        self
    }

    /// Called with the text on Enter, in a field of one line.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }
}

impl From<Input> for Widget {
    fn from(value: Input) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let look = |theme: &Theme, field: Self, focused: bool| {
                let line = if focused {
                    theme.ring
                } else {
                    theme.foreground
                };
                frame(field, theme.background, line)
            };
            let mut field = BareInput::new(value.label.clone(), value.controller.clone(), look)
                .placeholder(value.placeholder.clone())
                .style(lettering(theme.foreground, 13.0))
                .enabled(value.enabled);
            if let Some((min, max)) = value.lines {
                field = field.lines(min, max);
            }
            if let Some(on_submit) = value.on_submit.clone() {
                field = field.on_submit(move |text| on_submit(text));
            }
            field.into()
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
