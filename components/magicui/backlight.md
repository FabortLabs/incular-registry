# Backlight

A glow in the colours of a picture, on the wall behind it.

```sh
cargo incular add magicui/backlight
```

- Works with incular 0.1.6

## Usage

```rust
use crate::ui::{magicui::backlight::Backlight, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new()
        .width(300.0)
        .height(170.0)
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(300.0, 170.0),
            GradientStops::even(&[hex(0x06_b6_d4), hex(0x7c_3a_ed), hex(0xf9_73_15)]),
        ));
    Backlight::new(picture).into()
}
```

## ui/magicui/backlight.rs

```rust
//! A glow in the colours of a picture, on the wall behind it.

use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, ImageFiltered},
};

/// The child is drawn twice, so it must be something that looks the same each
/// time: a picture or a drawing, not a field or a player.
#[derive(Clone)]
pub struct Backlight {
    child: Widget,
    blur: f32,
    opacity: f32,
}

impl Backlight {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            blur: 28.0,
            opacity: 0.8,
        }
    }

    /// How far the glow spreads.
    #[must_use]
    pub fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// How strong the glow is, from 0 to 1.
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
}

impl From<Backlight> for Widget {
    fn from(value: Backlight) -> Self {
        let glow = ImageFiltered::blur(value.blur, value.child.clone());
        let glow = IgnorePointer::new(ExcludeSemantics::new(Opacity::new(value.opacity, glow)));
        Stack::new([Self::from(Positioned::fill(glow)), value.child])
            .clip_behavior(Clip::None)
            .into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
