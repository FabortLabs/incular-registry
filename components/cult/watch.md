# Watch

A watch around what you give it.

```sh
cargo incular add cult/watch
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{cult::watch::Watch, now::now, theme::{Theme, hex}};
use incular::prelude::*;

/// With the time of now on it.
fn face() -> Widget {
    let face = now(|now| {
        let minutes = now.local().div_euclid(60);
        let time = format!("{:02}\n{:02}", minutes.div_euclid(60) % 24, minutes % 60);
        let style = Theme::title(hex(0x00fd_ba74))
            .font_size(52.0)
            .line_height_absolute(54.0)
            .font_features("\"tnum\"");
        Text::new(time).style(style).align(TextAlign::Center).into()
    });
    Container::new()
        .color(Color::BLACK)
        .child(Center::new(face))
        .into()
}

pub fn preview() -> Widget {
    Watch::new(face()).into()
}
```

## Examples

### Band

```rust
use crate::ui::{cult::watch::Watch, now::now, theme::{Theme, hex}};
use incular::prelude::*;

/// With the time of now on it.
fn face() -> Widget {
    let face = now(|now| {
        let minutes = now.local().div_euclid(60);
        let time = format!("{:02}\n{:02}", minutes.div_euclid(60) % 24, minutes % 60);
        let style = Theme::title(hex(0x00fd_ba74))
            .font_size(52.0)
            .line_height_absolute(54.0)
            .font_features("\"tnum\"");
        Text::new(time).style(style).align(TextAlign::Center).into()
    });
    Container::new()
        .color(Color::BLACK)
        .child(Center::new(face))
        .into()
}

pub fn band() -> Widget {
    Watch::new(face()).width(130.0).band(hex(0x33_41_55)).into()
}
```

## ui/cult/watch.rs

```rust
//! A watch around what you give it.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

/// The screen is a little higher than it is wide.
#[derive(Clone)]
pub struct Watch {
    screen: Widget,
    width: f32,
    band: Color,
}

impl Watch {
    /// `screen` fills the display.
    #[must_use]
    pub fn new(screen: impl Into<Widget>) -> Self {
        Self {
            screen: screen.into(),
            width: 160.0,
            band: hex(0x00f9_7316),
        }
    }

    /// The width of the case. Defaults to 160.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub const fn band(mut self, band: Color) -> Self {
        self.band = band;
        self
    }
}

impl From<Watch> for Widget {
    fn from(value: Watch) -> Self {
        // Everything else follows from the width.
        let part = |of_160: f32| value.width * of_160 / 160.0;
        let filled = |color: Color, radius: f32| {
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(part(radius)))
        };
        let bit = |width: f32, height: f32, color: Color, radius: f32| {
            Container::new()
                .width(part(width))
                .height(part(height))
                .decoration(filled(color, radius))
        };
        let band = |width| bit(width, 60.0, value.band, 10.0);
        let screen = ClipRRect::new(part(28.0), value.screen);
        let case = Container::new()
            .width(part(160.0))
            .height(part(190.0))
            .padding(EdgeInsets::all(part(10.0)))
            .decoration(
                filled(Color::BLACK, 40.0)
                    .border(Border::new(part(4.0), hex(0xa8_a2_9e)))
                    .box_shadow(Theme::elevation()),
            )
            .child(screen);
        let crown = bit(10.0, 38.0, hex(0x78_71_6c), 4.0);
        let button = bit(6.0, 44.0, hex(0xa8_a2_9e), 3.0);
        SizedBox::new()
            .width(part(176.0))
            .height(part(270.0))
            .child(Stack::new([
                Positioned::new(band(112.0)).left(part(32.0)).top(0.0),
                Positioned::new(band(112.0)).left(part(32.0)).bottom(0.0),
                Positioned::new(crown).right(0.0).top(part(76.0)),
                Positioned::new(button).right(part(4.0)).top(part(130.0)),
                Positioned::new(case).left(part(8.0)).top(part(40.0)),
            ]))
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
