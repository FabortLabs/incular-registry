# Slider

A blocky slider.

```sh
cargo incular add eightbit/slider
```

- Works with incular 0.1.6
- Also adds: bare_slider, eightbit/pixel, slider, theme

## Usage

```rust
use crate::ui::eightbit::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Speed", Signal::new(40.0)).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::eightbit::slider::Slider;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Slider::new("Speed", Signal::new(70.0))
        .enabled(false)
        .into()
}
```

## ui/eightbit/slider.rs

```rust
//! A blocky slider.

use super::{
    super::{bare_slider::BareSlider, slider::Scale, theme::Theme},
    pixel::{PIXEL, frame},
};
use incular::prelude::*;

/// Bound to a signal you own. From 0 to 100 in steps of 1 at first.
#[derive(Clone)]
pub struct Slider {
    label: String,
    value: Signal<f64>,
    scale: Scale,
    enabled: bool,
}

const THUMB: f32 = 20.0;

impl Slider {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(0.0, 100.0, 1.0),
            enabled: true,
        }
    }

    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

fn draw(theme: &Theme, share: f32) -> Widget {
    let fill = FractionallySizedBox::new(Container::new().color(theme.primary))
        .width_factor(share)
        .height_factor(1.0)
        .alignment(Alignment::CENTER_LEFT);
    let track = SizedBox::new()
        .width(f32::INFINITY)
        .height(PIXEL * 2.0)
        .child(fill);
    let track = frame(track, theme.muted, theme.foreground);
    let inner = 2.0_f32.mul_add(-PIXEL, THUMB);
    let thumb = SizedBox::new().width(inner).height(inner + PIXEL);
    let thumb = frame(thumb, theme.background, theme.foreground);
    let thumb = Align::new(Alignment::new(share.mul_add(2.0, -1.0), 0.0), thumb);
    let layers = [
        Positioned::fill(Align::new(Alignment::CENTER, track)),
        Positioned::fill(thumb),
    ];
    SizedBox::new()
        .height(28.0)
        .child(Stack::new(layers))
        .into()
}

impl From<Slider> for Widget {
    fn from(value: Slider) -> Self {
        BareSlider::new(value.label, value.value, THUMB, draw)
            .scale(value.scale)
            .enabled(value.enabled)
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
