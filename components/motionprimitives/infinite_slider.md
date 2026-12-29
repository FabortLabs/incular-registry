# Infinite slider

A row or column that slides on and on, and takes its time under the pointer.

```sh
cargo incular add motionprimitives/infinite_slider
```

- Works with incular 0.1.6
- Also adds: magicui/marquee

## Usage

```rust
use crate::ui::{badge::Badge, motionprimitives::infinite_slider::InfiniteSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    slider().into()
}

fn slider() -> InfiniteSlider {
    let places = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan", "Hobart"];
    InfiniteSlider::new(places.map(Badge::new)).gap(12.0)
}
```

## Examples

### The other way

```rust
use crate::ui::{badge::Badge, motionprimitives::infinite_slider::InfiniteSlider};
use incular::prelude::*;

pub fn reverse() -> Widget {
    slider().reverse().into()
}

fn slider() -> InfiniteSlider {
    let places = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan", "Hobart"];
    InfiniteSlider::new(places.map(Badge::new)).gap(12.0)
}
```

### Upwards

```rust
use crate::ui::{badge::Badge, motionprimitives::infinite_slider::InfiniteSlider};
use incular::prelude::*;

pub fn vertical() -> Widget {
    SizedBox::new()
        .height(140.0)
        .child(slider().vertical())
        .into()
}

fn slider() -> InfiniteSlider {
    let places = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan", "Hobart"];
    InfiniteSlider::new(places.map(Badge::new)).gap(12.0)
}
```

## ui/motionprimitives/infinite_slider.rs

```rust
//! A row or column that slides on and on, and takes its time under the
//! pointer.

use super::super::magicui::marquee::Marquee;
use incular::prelude::*;
use std::time::Duration;

/// Assistive technology reads the content once, however often it repeats.
#[derive(Clone)]
pub struct InfiniteSlider(Marquee);

impl InfiniteSlider {
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        let slider = Marquee::new(children).period(Duration::from_secs(10));
        Self(slider.hover_speed(0.25))
    }

    /// Slides upwards. The parent must bound the height.
    #[must_use]
    pub fn vertical(self) -> Self {
        Self(self.0.vertical())
    }

    #[must_use]
    pub fn reverse(self) -> Self {
        Self(self.0.reverse(true))
    }

    /// How long the content takes to move by its own length.
    #[must_use]
    pub fn period(self, period: Duration) -> Self {
        Self(self.0.period(period))
    }

    /// Under the pointer, as a part of its own speed. Defaults to a quarter.
    #[must_use]
    pub fn hover_speed(self, speed: f32) -> Self {
        Self(self.0.hover_speed(speed))
    }

    /// The space between children.
    #[must_use]
    pub fn gap(self, gap: f32) -> Self {
        Self(self.0.gap(gap))
    }
}

impl From<InfiniteSlider> for Widget {
    fn from(value: InfiniteSlider) -> Self {
        value.0.into()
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
