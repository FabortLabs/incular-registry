# Switch

A blocky switch with its label.

```sh
cargo incular add eightbit/switch
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, theme

## Usage

```rust
use crate::ui::eightbit::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Vibration", Signal::new(true)).into()
}
```

## Examples

### Off

```rust
use crate::ui::eightbit::switch::Switch;
use incular::prelude::*;

pub fn off() -> Widget {
    Switch::new("Subtitles", Signal::new(false)).into()
}
```

### Disabled

```rust
use crate::ui::eightbit::switch::Switch;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Switch::new("Online play", Signal::new(false))
        .enabled(false)
        .into()
}
```

## ui/eightbit/switch.rs

```rust
//! A blocky switch with its label.

use super::{
    super::{pressable::Pressable, theme::Theme},
    pixel::{frame, words},
};
use incular::{prelude::*, widgets::AnimatedAlign};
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
    let (fill, knob) = if on {
        (theme.primary, theme.primary_foreground)
    } else {
        (theme.muted, theme.foreground)
    };
    // The track shows all around the knob, so that on and off are not the
    // same picture mirrored.
    let knob = Container::new().width(12.0).height(8.0).color(knob);
    let side = if on { 1.0 } else { -1.0 };
    let knob = AnimatedAlign::new(
        AlignmentDirectional::new(side, 0.0),
        Duration::from_millis(120),
        knob,
    );
    let track = Container::new()
        .width(40.0)
        .height(16.0)
        .padding(EdgeInsets::all(4.0))
        .child(knob);
    frame(track, fill, theme.foreground)
}

impl From<Switch> for Widget {
    fn from(value: Switch) -> Self {
        Builder::new(move |_| {
            let on = value.on.get();
            let (label, signal) = (value.label.clone(), value.on.clone());
            Pressable::new(value.label.clone(), move |theme, state| {
                let text = words(label.clone(), theme.foreground, 13.0);
                let row = Row::new([track(theme, on), Flexible::new(text).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(12.0);
                let row = Padding::new(EdgeInsets::symmetric(0.0, 2.0), row);
                Opacity::new(if state.enabled { 1.0 } else { 0.5 }, row).into()
            })
            .enabled(value.enabled)
            .radius(0.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Switch).toggled(on))
            .on_press(move || {
                signal.update(|on| *on = !*on);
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
