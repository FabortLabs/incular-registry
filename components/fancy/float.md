# Float

Something that hovers in place, never quite still.

```sh
cargo incular add fancy/float
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{badge::Badge, fancy::float::Float};
use incular::prelude::*;

pub fn preview() -> Widget {
    let words = ["Light", "as", "a", "feather"];
    let floating = words
        .into_iter()
        .zip([0.0, 0.3, 0.55, 0.8])
        .map(|(word, offset)| Float::new(Badge::new(word)).offset(offset));
    Row::new(floating)
        .main_axis_size(MainAxisSize::Min)
        .spacing(32.0)
        .into()
}
```

## ui/fancy/float.rs

```rust
//! Something that hovers in place, never quite still.

use super::super::motion::Looping;
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

#[derive(Clone)]
pub struct Float {
    child: Widget,
    reach: Offset,
    tilt: f32,
    offset: f32,
}

impl Float {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            reach: Offset::new(6.0, 12.0),
            tilt: 0.05,
            offset: 0.0,
        }
    }

    /// How far it moves each way.
    #[must_use]
    pub fn reach(mut self, reach: Offset) -> Self {
        self.reach = reach;
        self
    }

    /// How far it leans each way, in radians.
    #[must_use]
    pub fn tilt(mut self, radians: f32) -> Self {
        self.tilt = radians;
        self
    }

    /// Where in its round it starts, from 0 to 1, so that neighbours do not
    /// move as one.
    #[must_use]
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }
}

impl From<Float> for Widget {
    fn from(value: Float) -> Self {
        Looping::new(Duration::from_secs(30), move |phase| {
            // Different speeds each way, all whole so that the round closes.
            let wave = |rounds: f32| ((phase + value.offset) * rounds * TAU).sin();
            let place = Offset::new(wave(4.0) * value.reach.x, wave(3.0) * value.reach.y);
            Transform::translation(
                place,
                Transform::rotation(wave(2.0) * value.tilt, value.child.clone()),
            )
            .into()
        })
        .into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
