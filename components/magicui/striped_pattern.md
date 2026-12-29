# Striped pattern

Slanted stripes for a background.

```sh
cargo incular add magicui/striped_pattern
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::magicui::striped_pattern::StripedPattern;
use incular::prelude::*;

pub fn preview() -> Widget {
    StripedPattern::new().into()
}
```

## Examples

### Wide stripes

Leaning the other way.

```rust
use crate::ui::magicui::striped_pattern::StripedPattern;
use incular::prelude::*;

pub fn wide() -> Widget {
    StripedPattern::new()
        .spacing(32.0)
        .width(16.0)
        .angle(-30.0)
        .into()
}
```

## ui/magicui/striped_pattern.rs

```rust
//! Slanted stripes for a background.

use super::super::{
    drawing::{filling, stroke},
    theme::Theme,
};
use incular::prelude::*;

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct StripedPattern {
    spacing: f32,
    width: f32,
    angle: f32,
}

impl Default for StripedPattern {
    fn default() -> Self {
        Self::new()
    }
}

impl StripedPattern {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            spacing: 10.0,
            width: 1.0,
            angle: 45.0,
        }
    }

    /// The distance from stripe to stripe, at least 2.
    #[must_use]
    pub const fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(2.0);
        self
    }

    /// The width of a stripe.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The slant in degrees. 0 is upright, and more leans to the right.
    #[must_use]
    pub const fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }
}

#[derive(PartialEq)]
struct Stripes {
    spacing: f32,
    width: f32,
    angle: f32,
    color: Color,
}

fn draw(stripes: &Stripes, canvas: &mut Canvas, size: Size) {
    let (sin, cos) = stripes.angle.to_radians().sin_cos();
    // Long and wide enough to cover every corner, however it is turned.
    let reach = size.width.hypot(size.height) / 2.0;
    let paint = stroke(stripes.color, stripes.width);
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    let places = (0_u16..)
        .map(|index| f32::from(index).mul_add(stripes.spacing, -reach))
        .take_while(|place| *place < reach);
    for place in places {
        let base = Offset::new(cos.mul_add(place, middle.x), sin.mul_add(place, middle.y));
        canvas.draw_line(
            Offset::new(sin.mul_add(-reach, base.x), cos.mul_add(reach, base.y)),
            Offset::new(sin.mul_add(reach, base.x), cos.mul_add(-reach, base.y)),
            &paint,
        );
    }
}

impl From<StripedPattern> for Widget {
    fn from(value: StripedPattern) -> Self {
        Builder::new(move |context| {
            let stripes = Stripes {
                spacing: value.spacing,
                width: value.width,
                angle: value.angle,
                color: Theme::of(context).border,
            };
            ClipRect::new(filling(stripes, draw)).into()
        })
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
