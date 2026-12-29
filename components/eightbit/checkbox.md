# Checkbox

A blocky checkbox with its label.

```sh
cargo incular add eightbit/checkbox
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable

## Usage

```rust
use crate::ui::eightbit::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Show hints", Signal::new(true)).into()
}
```

## Examples

### Not checked

```rust
use crate::ui::eightbit::checkbox::Checkbox;
use incular::prelude::*;

pub fn unchecked() -> Widget {
    Checkbox::new("Hard mode", Signal::new(false)).into()
}
```

### Disabled

```rust
use crate::ui::eightbit::checkbox::Checkbox;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Checkbox::new("Cloud saves", Signal::new(true))
        .enabled(false)
        .into()
}
```

## ui/eightbit/checkbox.rs

```rust
//! A blocky checkbox with its label.

use super::{
    super::pressable::Pressable,
    pixel::{frame, sprite, words},
};
use incular::prelude::*;

/// Bound to a signal you own.
#[derive(Clone)]
pub struct Checkbox {
    label: String,
    checked: Signal<bool>,
    enabled: bool,
}

const CHECK: [&str; 7] = [
    ".......", "......0", ".....00", "0...00.", "00.00..", ".000...", "..0....",
];

impl Checkbox {
    #[must_use]
    pub fn new(label: impl Into<String>, checked: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            checked,
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl From<Checkbox> for Widget {
    fn from(value: Checkbox) -> Self {
        Builder::new(move |_| {
            let checked = value.checked.get();
            let (label, signal) = (value.label.clone(), value.checked.clone());
            Pressable::new(value.label.clone(), move |theme, state| {
                let (fill, ink) = if checked {
                    (theme.primary, theme.primary_foreground)
                } else {
                    (theme.background, Color::TRANSPARENT)
                };
                let check = sprite(&CHECK, &[ink], Size::new(14.0, 14.0));
                let square = frame(check, fill, theme.foreground);
                let text = words(label.clone(), theme.foreground, 13.0);
                let row = Row::new([square, Flexible::new(text).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(12.0);
                let row = Padding::new(EdgeInsets::symmetric(0.0, 2.0), row);
                Opacity::new(if state.enabled { 1.0 } else { 0.5 }, row).into()
            })
            .enabled(value.enabled)
            .radius(0.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Checkbox).checked(checked))
            .on_press(move || {
                signal.update(|checked| *checked = !*checked);
            })
            .into()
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
