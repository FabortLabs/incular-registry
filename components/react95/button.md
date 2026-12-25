# Button

A bevelled button that sinks when pressed.

```sh
cargo incular add react95/button
```

- Works with incular 0.1.6
- Also adds: pressable, react95/classic, theme

## Usage

```rust
use crate::ui::react95::button::Button;
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("Cancel").into()
}
```

## Examples

### Primary

The one that Enter presses has a dark edge.

```rust
use crate::ui::react95::button::Button;
use incular::prelude::*;

pub fn primary() -> Widget {
    Button::new("OK").primary().into()
}
```

### Disabled

```rust
use crate::ui::react95::button::Button;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Button::new("Apply").enabled(false).into()
}
```

## ui/react95/button.rs

```rust
//! A bevelled button that sinks when pressed.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        theme::Theme,
    },
    classic::{BEVEL, Classic, Edge, bevel},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Button {
    label: String,
    primary: bool,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Button {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            primary: false,
            enabled: true,
            on_press: None,
        }
    }

    /// Outlines the button that people want most often.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.primary = true;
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

fn draw(theme: &Theme, label: &str, primary: bool, state: Interaction) -> Widget {
    const HEIGHT: f32 = 36.0;
    const OUTLINE: f32 = 2.0;
    let classic = Classic::of(theme);
    let (edge, down) = if state.pressed {
        (Edge::Pressed, 1.0)
    } else {
        (Edge::Button, 0.0)
    };
    let color = if state.enabled {
        classic.text
    } else {
        classic.disabled
    };
    let (outline, height) = if primary {
        (OUTLINE, 2.0f32.mul_add(-OUTLINE, HEIGHT))
    } else {
        (0.0, HEIGHT)
    };
    let text = Text::new(label)
        .style(Theme::text(color))
        .max_lines(Some(1));
    let content = Container::new()
        .height(2.0f32.mul_add(-BEVEL, height))
        .padding(EdgeInsets::symmetric(12.0, 0.0))
        .child(
            Row::new([Transform::translation(Offset::new(down, down), text)])
                .main_axis_size(MainAxisSize::Min),
        );
    let button = bevel(&classic, edge, classic.face, content);
    if !primary {
        return button;
    }
    Container::new()
        .color(classic.darkest)
        .padding(EdgeInsets::all(outline))
        .child(button)
        .into()
}

impl From<Button> for Widget {
    fn from(value: Button) -> Self {
        let (label, primary) = (value.label.clone(), value.primary);
        let mut pressable = Pressable::new(value.label, move |theme, state| {
            draw(theme, &label, primary, state)
        })
        .radius(0.0)
        .enabled(value.enabled);
        if let Some(on_press) = value.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
