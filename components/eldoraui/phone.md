# Phone

The frame of a phone around a picture of your app.

```sh
cargo incular add eldoraui/phone
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{eldoraui::phone::Phone, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // A picture of your app goes here.
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(200.0, 400.0),
        GradientStops::even(&[hex(0x4f_46_e5), hex(0xec_48_99)]),
    );
    Phone::new(Container::new().background(screen)).into()
}
```

## ui/eldoraui/phone.rs

```rust
//! The frame of a phone around a picture of your app.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

/// Its height is twice its width and a bit.
#[derive(Clone)]
pub struct Phone {
    width: f32,
    screen: Widget,
}

impl Phone {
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

impl From<Phone> for Widget {
    fn from(value: Phone) -> Self {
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
                    .width(part(4.0))
                    .height(part(height))
                    .decoration(filled(hex(0x3f_42_45), part(1.5))),
            )
            .top(part(top))
        };
        let screen = Stack::new([
            Positioned::fill(value.screen),
            Positioned::new(Center::new(
                Container::new()
                    .width(part(54.0))
                    .height(part(16.0))
                    .decoration(filled(Color::BLACK, part(8.0))),
            ))
            .left(0.0)
            .right(0.0)
            .top(part(8.0))
            .height(part(16.0)),
        ]);
        let body = Container::new()
            .padding(EdgeInsets::all(part(7.0)))
            .decoration(
                filled(Color::BLACK, part(32.0))
                    .border(Border::new(part(2.0), hex(0x6b_6f_73)))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(part(24.0), screen));
        SizedBox::new()
            .width(part(200.0))
            .height(part(410.0))
            .child(Stack::new([
                button(78.0, 20.0).left(0.0),
                button(112.0, 34.0).left(0.0),
                button(152.0, 34.0).left(0.0),
                button(124.0, 52.0).right(0.0),
                Positioned::fill(Padding::new(EdgeInsets::symmetric(part(2.0), 0.0), body)),
            ]))
            .into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
