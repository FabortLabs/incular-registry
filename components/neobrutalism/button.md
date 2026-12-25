# Button

A button that moves onto its own shadow.

```sh
cargo incular add neobrutalism/button
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, pressable, theme

## Usage

```rust
use crate::ui::neobrutalism::button::Button;
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("Press me").into()
}
```

## Examples

### Neutral

```rust
use crate::ui::neobrutalism::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn neutral() -> Widget {
    Button::new("Neutral")
        .variant(ButtonVariant::Neutral)
        .into()
}
```

### Reverse

Its shadow appears under the pointer instead of going away.

```rust
use crate::ui::neobrutalism::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn reverse() -> Widget {
    Button::new("Reverse")
        .variant(ButtonVariant::Reverse)
        .into()
}
```

### Flat

Without a shadow.

```rust
use crate::ui::neobrutalism::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn flat() -> Widget {
    Button::new("Flat").variant(ButtonVariant::Flat).into()
}
```

### Disabled

```rust
use crate::ui::neobrutalism::button::Button;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Button::new("Not yet").enabled(false).into()
}
```

## ui/neobrutalism/button.rs

```rust
//! A button that moves onto its own shadow.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        theme::Theme,
    },
    brutal::{Brutal, SHADOW},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
    /// Covers its shadow when hovered.
    #[default]
    Main,
    /// Like `Main`, in the colour of the page.
    Neutral,
    /// Lifts off to show a shadow when hovered.
    Reverse,
    Flat,
}

#[derive(Clone)]
pub struct Button {
    label: String,
    variant: ButtonVariant,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Button {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::default(),
            enabled: true,
            on_press: None,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }
}

fn draw(theme: &Theme, label: &str, variant: ButtonVariant, state: Interaction) -> Widget {
    let brutal = Brutal::of(theme);
    let active = state.hovered || state.pressed;
    let (fill, text) = if variant == ButtonVariant::Neutral {
        (theme.background, theme.foreground)
    } else {
        (brutal.main, brutal.main_foreground)
    };
    let (moved, shadow) = match (variant, active) {
        (ButtonVariant::Main | ButtonVariant::Neutral, true) => (SHADOW, 0.0),
        (ButtonVariant::Main | ButtonVariant::Neutral, false) => (0.0, SHADOW),
        (ButtonVariant::Reverse, true) => (-SHADOW, SHADOW),
        (ButtonVariant::Reverse, false) | (ButtonVariant::Flat, _) => (0.0, 0.0),
    };
    let face = Container::new()
        .height(40.0)
        .padding(EdgeInsets::symmetric(16.0, 0.0))
        .decoration(brutal.decoration(fill, shadow))
        .child(
            Row::new([Text::new(label)
                .style(Theme::label(text))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        );
    Opacity::new(
        if state.enabled { 1.0 } else { 0.5 },
        Transform::translation(Offset::new(moved, moved), face),
    )
    .into()
}

impl From<Button> for Widget {
    fn from(value: Button) -> Self {
        let (label, variant) = (value.label.clone(), value.variant);
        let mut pressable = Pressable::new(value.label, move |theme, state| {
            draw(theme, &label, variant, state)
        })
        .enabled(value.enabled);
        if let Some(on_press) = value.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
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
