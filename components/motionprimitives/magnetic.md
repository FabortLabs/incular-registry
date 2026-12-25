# Magnetic

Something that is drawn a little towards the pointer.

```sh
cargo incular add motionprimitives/magnetic
```

- Works with incular 0.1.6
- Also adds: motion, pointer

## Usage

```rust
use crate::ui::{button::Button, motionprimitives::magnetic::Magnetic};
use incular::prelude::*;

pub fn preview() -> Widget {
    Magnetic::new(Button::new("Come closer")).into()
}
```

## Examples

### Strength

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    motionprimitives::magnetic::Magnetic,
};
use incular::prelude::*;

pub fn strength() -> Widget {
    let buttons = [("Weak", 0.15), ("Strong", 0.8)].map(|(label, strength)| {
        let button = Button::new(label).variant(ButtonVariant::Outline);
        Magnetic::new(button).strength(strength)
    });
    Row::new(buttons).main_axis_size(MainAxisSize::Min).into()
}
```

## ui/motionprimitives/magnetic.rs

```rust
//! Something that is drawn a little towards the pointer.

use super::super::{motion::glide, pointer::leaning};
use incular::prelude::*;
use std::time::Duration;

/// It leans out of its place while the pointer is on it or near it.
#[derive(Clone)]
pub struct Magnetic {
    child: Widget,
    strength: f32,
    range: f32,
}

impl Magnetic {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            strength: 0.4,
            range: 40.0,
        }
    }

    /// The part of the way to the pointer that it goes, from 0 to 1. Defaults
    /// to 0.4.
    #[must_use]
    pub fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// How far around it the pointer pulls, which is room that it takes.
    /// Defaults to 40.
    #[must_use]
    pub fn range(mut self, range: f32) -> Self {
        self.range = range;
        self
    }
}

impl From<Magnetic> for Widget {
    fn from(value: Magnetic) -> Self {
        leaning(move |pointed| {
            let goal = pointed.map_or(Offset::ZERO, |pointed| {
                let at = pointed.from_middle;
                Offset::new(at.x * value.strength, at.y * value.strength)
            });
            let child = value.child.clone();
            let child = glide(goal, goal, Duration::from_millis(200), move |at| {
                Transform::translation(at, child.clone()).into()
            });
            Padding::new(EdgeInsets::all(value.range), child).into()
        })
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
