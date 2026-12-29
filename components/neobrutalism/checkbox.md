# Checkbox

An outlined checkbox with its label.

```sh
cargo incular add neobrutalism/checkbox
```

- Works with incular 0.1.6
- Also adds: icon, neobrutalism/brutal, pressable, theme

## Usage

```rust
use crate::ui::neobrutalism::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Accept the terms", Signal::new(true)).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::neobrutalism::checkbox::Checkbox;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Checkbox::new("Not available", Signal::new(false))
        .enabled(false)
        .into()
}
```

## ui/neobrutalism/checkbox.rs

```rust
//! An outlined checkbox with its label.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::{Interaction, Pressable},
        theme::Theme,
    },
    brutal::Brutal,
};
use incular::prelude::*;

/// Bound to a signal you own.
#[derive(Clone)]
pub struct Checkbox {
    label: String,
    checked: Signal<bool>,
    enabled: bool,
}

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

fn draw(theme: &Theme, label: &str, checked: bool, state: Interaction) -> Widget {
    const SIZE: f32 = 18.0;
    let brutal = Brutal::of(theme);
    let (fill, mark): (Color, Widget) = if checked {
        (
            brutal.main,
            icon(Glyph::Check, 14.0, brutal.main_foreground),
        )
    } else {
        (theme.background, SizedBox::shrink().into())
    };
    let square = Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(brutal.decoration(fill, 0.0))
        .child(mark);
    let text = Text::new(label).style(Theme::label(theme.foreground));
    let row = Row::new([Widget::from(square), Flexible::new(text).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0);
    let padded = Padding::new(EdgeInsets::symmetric(0.0, 4.0), row);
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, padded).into()
}

impl From<Checkbox> for Widget {
    fn from(value: Checkbox) -> Self {
        Builder::new(move |_| {
            let checked = value.checked.get();
            let (label, signal) = (value.label.clone(), value.checked.clone());
            Pressable::new(value.label.clone(), move |theme, state| {
                draw(theme, &label, checked, state)
            })
            .enabled(value.enabled)
            .semantics(move |semantics| semantics.role(SemanticRole::Checkbox).checked(checked))
            .on_press(move || {
                signal.set(!signal.get_untracked());
            })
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
