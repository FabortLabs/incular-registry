# Input

An outlined text field.

```sh
cargo incular add neobrutalism/input
```

- Works with incular 0.1.6
- Also adds: bare_input, neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    Input::new("Email", TextEditingController::new())
        .placeholder("you@example.com")
        .into()
}
```

## Examples

### Several lines

It grows with its text, up to six lines here.

```rust
use crate::ui::neobrutalism::input::Input;
use incular::prelude::*;

pub fn lines() -> Widget {
    let text = TextEditingController::with_text("Dear neighbour,\nyour cat is on my roof again.");
    Input::new("Letter", text).lines(3, 6).into()
}
```

### Disabled

```rust
use crate::ui::neobrutalism::input::Input;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Input::new("Email", TextEditingController::new())
        .placeholder("Not now")
        .enabled(false)
        .into()
}
```

## ui/neobrutalism/input.rs

```rust
//! An outlined text field.

use super::{
    super::{bare_input::BareInput, theme::Theme},
    brutal::Brutal,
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

fn frame(theme: &Theme, field: Widget, focused: bool) -> Widget {
    let brutal = Brutal::of(theme);
    let field = Container::new()
        .padding(EdgeInsets::all(2.0))
        .decoration(brutal.decoration(theme.background, 0.0))
        .child(field);
    let ring = if focused {
        theme.foreground
    } else {
        Color::TRANSPARENT
    };
    Container::new()
        .padding(EdgeInsets::all(2.0))
        .decoration(
            BoxDecoration::new()
                .border(Border::new(2.0, ring))
                .border_radius(BorderRadius::circular(brutal.radius + 4.0)),
        )
        .child(Padding::new(EdgeInsets::all(2.0), field))
        .into()
}

impl From<Input> for Widget {
    fn from(value: Input) -> Self {
        let mut field = BareInput::new(value.label, value.controller, frame)
            .placeholder(value.placeholder)
            .enabled(value.enabled);
        if let Some((min, max)) = value.lines {
            field = field.lines(min, max);
        }
        if let Some(on_submit) = value.on_submit {
            field = field.on_submit(move |text| on_submit(text));
        }
        field.into()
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
