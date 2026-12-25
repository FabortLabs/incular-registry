# Laptop

The frame of a laptop around a picture of your app.

```sh
cargo incular add eldoraui/laptop
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{eldoraui::laptop::Laptop, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    // A picture of your app goes here.
    let screen = LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 200.0),
        GradientStops::even(&[hex(0x0e_74_90), hex(0x4f_46_e5)]),
    );
    Laptop::new(Container::new().background(screen)).into()
}
```

## ui/eldoraui/laptop.rs

```rust
//! The frame of a laptop around a picture of your app.

use super::super::theme::hex;
use incular::prelude::*;

#[derive(Clone)]
pub struct Laptop {
    width: f32,
    screen: Widget,
}

impl Laptop {
    /// `screen` fills the display, which is 16 by 10.
    #[must_use]
    pub fn new(screen: impl Into<Widget>) -> Self {
        Self {
            width: 400.0,
            screen: screen.into(),
        }
    }

    /// The default is 400.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl From<Laptop> for Widget {
    fn from(value: Laptop) -> Self {
        // Everything else follows from the width.
        let part = |of_400: f32| value.width * of_400 / 400.0;
        let gray = |height: f32, top: u32, bottom: u32| {
            LinearGradient::new(
                Offset::ZERO,
                Offset::new(0.0, part(height)),
                GradientStops::even(&[hex(top), hex(bottom)]),
            )
        };
        let lid = Container::new()
            .width(part(320.0))
            .padding(EdgeInsets::only(
                part(8.0),
                part(8.0),
                part(8.0),
                part(12.0),
            ))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x0c_0c_0d))
                    .border(Border::new(part(1.5), hex(0x6e_71_76)))
                    .border_radius(BorderRadius::circular(part(12.0))),
            )
            .child(AspectRatio::new(
                1.6,
                ClipRRect::new(part(4.0), value.screen),
            ));
        let notch = Container::new()
            .width(part(60.0))
            .height(part(5.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x8d_90_96))
                    .border_radius(BorderRadius::circular(part(2.5))),
            );
        let base = Container::new()
            .width(part(400.0))
            .height(part(14.0))
            .alignment(Alignment::TOP_CENTER)
            .decoration(
                BoxDecoration::new()
                    .gradient(gray(14.0, 0xd2_d4_d8, 0x8b_8e_94))
                    .border_radius(BorderRadius::circular(part(7.0))),
            )
            .child(notch);
        Column::new([lid, base])
            .main_axis_size(MainAxisSize::Min)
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
