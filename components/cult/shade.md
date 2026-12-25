# Shade

Rounded boxes inside each other, each shaded from top to bottom.

```sh
cargo incular add cult/shade
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## ui/cult/shade.rs

```rust
//! Rounded boxes inside each other, each shaded from top to bottom.

use super::super::{
    drawing::{behind, bounds},
    theme::Theme,
};
use incular::prelude::*;

/// One box, shaded from its first colour to its second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// How far inside the box around it this is, at the top and the sides,
    /// and at the bottom.
    pub inset: [f32; 2],
    pub colors: [Color; 2],
}

impl Layer {
    #[must_use]
    pub const fn new(inset: f32, top: Color, bottom: Color) -> Self {
        Self {
            inset: [inset; 2],
            colors: [top, bottom],
        }
    }
}

#[derive(PartialEq)]
struct Shade {
    radius: f32,
    layers: Vec<Layer>,
}

/// Draws `layers` behind `child`, the outermost first. `radius` is that of
/// the outermost.
#[must_use]
pub fn shade(
    radius: f32,
    layers: impl IntoIterator<Item = Layer>,
    child: impl Into<Widget>,
) -> Widget {
    let layers = layers.into_iter().collect();
    behind(child, Shade { radius, layers }, draw)
}

fn draw(shade: &Shade, canvas: &mut Canvas, size: Size) {
    let mut top = 0.0;
    let mut bottom = 0.0;
    for layer in &shade.layers {
        top += layer.inset[0];
        bottom += layer.inset[1];
        let around = bounds(size, top);
        let area = Rect::from_origin_size(
            around.origin,
            Size::new(around.size.width, (size.height - top - bottom).max(0.0)),
        );
        let paint = Paint::new().brush(LinearGradient::new(
            area.origin,
            Offset::new(area.origin.x, area.origin.y + area.size.height),
            GradientStops::even(&layer.colors),
        ));
        canvas.draw_rrect(RRect::uniform(area, (shade.radius - top).max(0.0)), &paint);
    }
}

/// Whether the theme is a dark one.
#[must_use]
pub const fn is_dark(theme: &Theme) -> bool {
    theme.background.red < theme.foreground.red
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
