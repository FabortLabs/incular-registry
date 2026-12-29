# Display

A computer screen on its stand.

```sh
cargo incular add cult/display
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{cult::display::Display, theme::{Theme, hex}};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 180.0),
        GradientStops::even(&[hex(0x1e_1b_4b), hex(0x7e_22_ce), hex(0xf9_a8_d4)]),
    );
    let text = Text::new("Good evening").style(Theme::title(Color::WHITE).font_size(24.0));
    let screen = Container::new()
        .decoration(BoxDecoration::new().gradient(light))
        .child(Center::new(text));
    Display::new(screen).into()
}
```

## ui/cult/display.rs

```rust
//! A computer screen on its stand.

use super::super::theme::{Theme, hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

/// The picture is 16 wide for each 9 of its height.
#[derive(Clone)]
pub struct Display {
    screen: Widget,
    width: f32,
}

impl Display {
    /// `screen` fills the display.
    #[must_use]
    pub fn new(screen: impl Into<Widget>) -> Self {
        Self {
            screen: screen.into(),
            width: 320.0,
        }
    }

    /// Defaults to 320.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl From<Display> for Widget {
    fn from(value: Display) -> Self {
        // Everything else follows from the width.
        let part = |of_320: f32| value.width * of_320 / 320.0;
        let screen = Container::new()
            .width(part(320.0))
            .height(part(183.0))
            .padding(EdgeInsets::all(part(6.0)))
            .decoration(
                BoxDecoration::new()
                    .color(Color::BLACK)
                    .border(Border::new(part(1.5), hex(0x9c_a3_af)))
                    .border_radius(BorderRadius::circular(part(10.0)))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(part(4.0), value.screen));
        let metal = |width: f32, height: f32, radius: f32, colors: [Color; 2]| {
            let light = LinearGradient::new(
                Offset::ZERO,
                Offset::new(0.0, part(height)),
                GradientStops::even(&colors),
            );
            Container::new()
                .width(part(width))
                .height(part(height))
                .decoration(
                    BoxDecoration::new()
                        .gradient(light)
                        .border_radius(BorderRadius::circular(part(radius))),
                )
        };
        let neck = metal(64.0, 44.0, 0.0, [hex(0x6b_72_80), hex(0xd1_d5_db)]);
        let foot = metal(104.0, 6.0, 3.0, [hex(0xe5_e7_eb), hex(0x9c_a3_af)]);
        Column::new([screen, neck, foot])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
