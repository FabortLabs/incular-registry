# Slider

An outlined slider.

```sh
cargo incular add neobrutalism/slider
```

- Works with incular 0.1.6
- Also adds: bare_slider, neobrutalism/brutal, slider, theme

## Usage

```rust
use crate::ui::neobrutalism::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Volume", Signal::new(40.0)).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::neobrutalism::slider::Slider;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Slider::new("Volume", Signal::new(70.0))
        .enabled(false)
        .into()
}
```

## ui/neobrutalism/slider.rs

```rust
//! An outlined slider.

use super::{
    super::{bare_slider::BareSlider, slider::Scale, theme::Theme},
    brutal::Brutal,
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

const THUMB: f32 = 22.0;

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
    let brutal = Brutal::of(theme);
    let round = |decoration: BoxDecoration, size: f32| {
        decoration.border_radius(BorderRadius::circular(size / 2.0))
    };
    let fill = FractionallySizedBox::new(Container::new().color(brutal.main))
        .width_factor(share)
        .height_factor(1.0)
        .alignment(Alignment::CENTER_LEFT);
    let fill = ClipRRect::new(BorderRadius::circular(7.0), fill);
    let track = Container::new()
        .width(f32::INFINITY)
        .height(14.0)
        .decoration(round(brutal.decoration(theme.background, 0.0), 14.0))
        .padding(EdgeInsets::all(2.0))
        .child(fill);
    let thumb = Container::new()
        .width(THUMB)
        .height(THUMB)
        .decoration(round(brutal.decoration(theme.background, 0.0), THUMB));
    let thumb = Align::new(Alignment::new(share.mul_add(2.0, -1.0), 0.0), thumb);
    let track = Align::new(Alignment::CENTER, track);
    let layers = [Positioned::fill(track), Positioned::fill(thumb)];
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
