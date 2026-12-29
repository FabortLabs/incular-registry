# Switch

An outlined switch with its label.

```sh
cargo incular add neobrutalism/switch
```

- Works with incular 0.1.6
- Also adds: motion, neobrutalism/brutal, pressable, theme

## Usage

```rust
use crate::ui::neobrutalism::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Loud mode", Signal::new(true)).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::neobrutalism::switch::Switch;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Switch::new("Quiet mode", Signal::new(false))
        .enabled(false)
        .into()
}
```

## ui/neobrutalism/switch.rs

```rust
//! An outlined switch with its label.

use super::{
    super::{motion::glide, pressable::Pressable, theme::Theme},
    brutal::Brutal,
};
use incular::prelude::*;
use std::time::Duration;

/// Bound to a signal you own.
#[derive(Clone)]
pub struct Switch {
    label: String,
    on: Signal<bool>,
    enabled: bool,
}

impl Switch {
    #[must_use]
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

fn track(theme: &Theme, on: bool) -> Widget {
    const WIDTH: f32 = 46.0;
    const HEIGHT: f32 = 26.0;
    const THUMB: f32 = 16.0;
    let (brutal, ground) = (Brutal::of(theme), theme.background);
    let goal = if on { 1.0 } else { 0.0 };
    let round = move |decoration: BoxDecoration, size: f32| {
        decoration.border_radius(BorderRadius::circular(size / 2.0))
    };
    let thumb = glide(goal, goal, Duration::from_millis(150), move |at: f32| {
        let thumb = Container::new()
            .width(THUMB)
            .height(THUMB)
            .decoration(round(brutal.decoration(ground, 0.0), THUMB));
        Align::new(Alignment::new(at.mul_add(2.0, -1.0), 0.0), thumb).into()
    });
    let fill = if on { brutal.main } else { theme.muted };
    Container::new()
        .width(WIDTH)
        .height(HEIGHT)
        .padding(EdgeInsets::symmetric(5.0, 0.0))
        .decoration(round(brutal.decoration(fill, 0.0), HEIGHT))
        .child(thumb)
        .into()
}

impl From<Switch> for Widget {
    fn from(value: Switch) -> Self {
        Builder::new(move |_| {
            let on = value.on.get();
            let (label, signal) = (value.label.clone(), value.on.clone());
            Pressable::new(value.label.clone(), move |theme, state| {
                let text = Text::new(label.clone()).style(Theme::label(theme.foreground));
                let row = Row::new([track(theme, on), Flexible::new(text).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(10.0);
                let row = Padding::new(EdgeInsets::symmetric(0.0, 4.0), row);
                Opacity::new(if state.enabled { 1.0 } else { 0.5 }, row).into()
            })
            .enabled(value.enabled)
            .semantics(move |semantics| semantics.role(SemanticRole::Switch).toggled(on))
            .on_press(move || {
                signal.update(|on| *on = !*on);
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
