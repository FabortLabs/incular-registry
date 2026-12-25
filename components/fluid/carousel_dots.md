# Carousel dots

Dots for a carousel; the current one is long, and can show how much of its time is over.

```sh
cargo incular add fluid/carousel_dots
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::fluid::carousel_dots::CarouselDots;
use incular::prelude::*;

pub fn preview() -> Widget {
    CarouselDots::new(5, Signal::new(1)).into()
}
```

## Examples

### Filling up

You say how far, from the clock that moves your slides.

```rust
use crate::ui::{fluid::carousel_dots::CarouselDots, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn progress() -> Widget {
    let (progress, current) = (Signal::new(0.0), Signal::new(1));
    let dots = CarouselDots::new(5, current.clone()).progress(progress.clone());
    let tick = move || {
        let part = progress.get() + 0.04;
        progress.set(if part > 1.0 { 0.0 } else { part });
        if part > 1.0 {
            current.update(|current| *current = (*current + 1) % 5);
        }
    };
    every(Duration::from_millis(100), Signal::new(true), tick, dots)
}
```

## ui/fluid/carousel_dots.rs

```rust
//! Dots for a carousel; the current one is long, and can show how much of its
//! time is over.

use super::super::{
    drawing::{bounds, filling},
    motion::glide,
    pressable::Pressable,
    theme::mix,
};
use incular::{painting::CornerRadii, prelude::*};
use std::time::Duration;

/// Which slide is current is a signal you own.
#[derive(Clone)]
pub struct CarouselDots {
    count: usize,
    current: Signal<usize>,
    progress: Option<Signal<f32>>,
}

impl CarouselDots {
    #[must_use]
    pub const fn new(count: usize, current: Signal<usize>) -> Self {
        Self {
            count,
            current,
            progress: None,
        }
    }

    /// Fills the current dot as far as `progress` says, from 0 to 1.
    #[must_use]
    pub fn progress(mut self, progress: Signal<f32>) -> Self {
        self.progress = Some(progress);
        self
    }

    fn dot(&self, index: usize) -> Widget {
        let on = index == self.current.get();
        let (current, progress) = (self.current.clone(), self.progress.clone());
        Pressable::new(format!("Go to slide {}", index + 1), move |theme, state| {
            let track = if state.hovered || state.pressed {
                55
            } else {
                75
            };
            let track = mix(theme.foreground, theme.background, track);
            let fill = theme.foreground;
            let wide = if on { WIDE } else { DOT };
            let part = match &progress {
                _ if !on => 0.0,
                Some(progress) => progress.get().clamp(0.0, 1.0),
                None => 1.0,
            };
            let dot = glide(wide, wide, Duration::from_millis(200), move |wide| {
                let dot = filling((part, on, track, fill), |value, canvas, size| {
                    let &(part, on, track, fill) = value;
                    let mut pill = |wide: f32, color: Color| {
                        let place = Rect::from_origin_size(
                            Offset::ZERO,
                            Size::new(wide, bounds(size, 0.0).size.height),
                        );
                        canvas.draw_rrect(
                            RRect::new(place, CornerRadii::uniform(DOT / 2.0)),
                            &Paint::new().color(color),
                        );
                    };
                    pill(size.width, track);
                    if on {
                        // It starts as a whole dot.
                        pill((size.width - DOT).mul_add(part, DOT), fill);
                    }
                });
                SizedBox::new().width(wide).height(DOT).child(dot).into()
            });
            // More than the dot can be pressed.
            Padding::new(EdgeInsets::symmetric(9.0, 9.0), dot).into()
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.selected(on))
        .on_press(move || {
            current.set(index);
        })
        .into()
    }
}

const DOT: f32 = 6.0;
const WIDE: f32 = 24.0;

impl From<CarouselDots> for Widget {
    fn from(value: CarouselDots) -> Self {
        Builder::new(move |_| {
            let dots = (0..value.count).map(|index| value.dot(index));
            Row::new(dots).main_axis_size(MainAxisSize::Min).into()
        })
        .into()
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
