# Button

A chunky button that sinks when pressed.

```sh
cargo incular add eightbit/button
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, theme

## Usage

```rust
use crate::ui::eightbit::button::Button;
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("START").into()
}
```

## Examples

### Secondary

```rust
use crate::ui::eightbit::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn secondary() -> Widget {
    Button::new("OPTIONS")
        .variant(ButtonVariant::Secondary)
        .into()
}
```

### Outline

```rust
use crate::ui::eightbit::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn outline() -> Widget {
    Button::new("CREDITS")
        .variant(ButtonVariant::Outline)
        .into()
}
```

### Destructive

```rust
use crate::ui::eightbit::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn destructive() -> Widget {
    Button::new("QUIT")
        .variant(ButtonVariant::Destructive)
        .into()
}
```

### Disabled

```rust
use crate::ui::eightbit::button::Button;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Button::new("CONTINUE").enabled(false).into()
}
```

## ui/eightbit/button.rs

```rust
//! A chunky button that sinks when pressed.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        theme::{Theme, mix},
    },
    pixel::{PIXEL, lettering, raised},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Destructive,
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
    let (fill, content) = match variant {
        ButtonVariant::Primary => (theme.primary, theme.primary_foreground),
        ButtonVariant::Secondary => (theme.secondary, theme.secondary_foreground),
        ButtonVariant::Outline => (theme.background, theme.foreground),
        ButtonVariant::Destructive => (theme.destructive, theme.destructive_foreground),
    };
    let fill = mix(fill, theme.background, if state.hovered { 10 } else { 0 });
    let shade = if state.pressed {
        fill
    } else {
        mix(fill, theme.input, 50)
    };
    let text = Padding::new(
        EdgeInsets::only(12.0, 8.0, 12.0 + PIXEL, 8.0 + PIXEL),
        Text::new(label)
            .style(lettering(content, 14.0).line_height_absolute(20.0))
            .max_lines(Some(1)),
    );
    let button = raised(text, fill, theme.foreground, shade);
    let sunk = if state.pressed { PIXEL / 2.0 } else { 0.0 };
    Opacity::new(
        if state.enabled { 1.0 } else { 0.5 },
        Transform::translation(Offset::new(0.0, sunk), button),
    )
    .into()
}

impl From<Button> for Widget {
    fn from(value: Button) -> Self {
        let (label, variant) = (value.label.clone(), value.variant);
        let mut pressable = Pressable::new(value.label, move |theme, state| {
            draw(theme, &label, variant, state)
        })
        .enabled(value.enabled)
        .radius(0.0);
        if let Some(on_press) = value.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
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
