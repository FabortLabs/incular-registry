# Screensaver

Something that drifts about and bounces off the edges.

```sh
cargo incular add fancy/screensaver
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{badge::Badge, fancy::screensaver::Screensaver};
use incular::prelude::*;

pub fn preview() -> Widget {
    Screensaver::new(Badge::new("Be right back")).into()
}
```

## ui/fancy/screensaver.rs

```rust
//! Something that drifts about and bounces off the edges.

use super::super::motion::Looping;
use incular::prelude::*;
use std::time::Duration;

/// Fills its parent, which must be bounded.
#[derive(Clone)]
pub struct Screensaver {
    child: Widget,
    period: Duration,
}

/// How often it crosses each way in one period. Without a common divisor, it
/// takes a whole period to come back to where it was.
const CROSSINGS: (f32, f32) = (5.0, 7.0);

impl Screensaver {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            period: Duration::from_secs(80),
        }
    }

    /// How long until the path repeats.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

/// From -1 to 1 and back, once as `phase` goes from 0 to 1.
#[must_use]
pub fn bounce(phase: f32) -> f32 {
    4.0f32.mul_add(-(phase.rem_euclid(1.0) - 0.5).abs(), 1.0)
}

impl From<Screensaver> for Widget {
    fn from(value: Screensaver) -> Self {
        let child = value.child;
        Looping::new(value.period, move |phase| {
            let x = bounce(phase.mul_add(CROSSINGS.0, 0.1));
            let y = bounce(phase.mul_add(CROSSINGS.1, 0.2));
            Align::new(Alignment::new(x, y), child.clone()).into()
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
