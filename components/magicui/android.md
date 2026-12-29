# Android

The frame of an Android phone around a picture of your app.

```sh
cargo incular add magicui/android
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{magicui::android::Android, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(180.0, 400.0),
        GradientStops::even(&[hex(0x05_96_69), hex(0x1e_40_af)]),
    );
    Android::new(Container::new().background(screen)).into()
}
```

## ui/magicui/android.rs

```rust
//! The frame of an Android phone around a picture of your app.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

/// Its height is twice its width and a bit.
#[derive(Clone)]
pub struct Android {
    width: f32,
    screen: Widget,
}

impl Android {
    /// `screen` fills the display.
    #[must_use]
    pub fn new(screen: impl Into<Widget>) -> Self {
        Self {
            width: 200.0,
            screen: screen.into(),
        }
    }

    /// The default is 200.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl From<Android> for Widget {
    fn from(value: Android) -> Self {
        // Everything else follows from the width.
        let part = |of_200: f32| value.width * of_200 / 200.0;
        let filled = |color: Color, radius: f32| {
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(radius))
        };
        let button = |top: f32, height: f32| {
            Positioned::new(
                Container::new()
                    .width(part(3.0))
                    .height(part(height))
                    .decoration(filled(hex(0x5f_63_68), part(1.0))),
            )
            .right(0.0)
            .top(part(top))
        };
        let camera = Container::new()
            .width(part(11.0))
            .height(part(11.0))
            .decoration(filled(Color::BLACK, part(5.5)));
        let screen = Stack::new([
            Positioned::fill(value.screen),
            Positioned::new(Center::new(camera))
                .left(0.0)
                .right(0.0)
                .top(part(9.0))
                .height(part(11.0)),
        ]);
        let body = Container::new()
            .padding(EdgeInsets::all(part(5.0)))
            .decoration(
                filled(hex(0x20_21_24), part(22.0))
                    .border(Border::new(part(1.5), hex(0x9a_a0_a6)))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(part(16.0), screen));
        SizedBox::new()
            .width(part(200.0))
            .height(part(420.0))
            .child(Stack::new([
                button(96.0, 58.0),
                button(172.0, 32.0),
                Positioned::fill(Padding::new(
                    EdgeInsets::only(0.0, 0.0, part(2.0), 0.0),
                    body,
                )),
            ]))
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
