# Pixel

The blocky frame and lettering that the 8-bit components share.

```sh
cargo incular add eightbit/pixel
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## ui/eightbit/pixel.rs

```rust
//! The blocky frame and lettering that the 8-bit components share.

use super::super::{
    drawing::{behind, drawing},
    letters::position,
    theme::Theme,
};
use incular::prelude::*;

/// The side of one "pixel".
pub const PIXEL: f32 = 4.0;

/// Lettering for these components. For the full effect, bundle a pixel font
/// such as Press Start 2P with your app and name it here.
#[must_use]
pub fn lettering(color: Color, size: f32) -> TextStyle {
    Theme::mono(TextStyle::new())
        .font_size(size)
        .font_weight(FontWeight::BOLD)
        .color(color)
}

#[derive(PartialEq)]
struct Frame {
    fill: Color,
    line: Color,
    shade: Option<Color>,
}

/// Puts `child` in a box whose corners are missing one pixel. The line needs
/// [`PIXEL`] on every side, which this adds.
#[must_use]
pub fn frame(child: impl Into<Widget>, fill: Color, line: Color) -> Widget {
    behind(
        Padding::new(EdgeInsets::all(PIXEL), child),
        Frame {
            fill,
            line,
            shade: None,
        },
        draw,
    )
}

/// A [`frame`] with a darker edge along the bottom and right, like a key that
/// sticks out.
#[must_use]
pub fn raised(child: impl Into<Widget>, fill: Color, line: Color, shade: Color) -> Widget {
    behind(
        Padding::new(EdgeInsets::all(PIXEL), child),
        Frame {
            fill,
            line,
            shade: Some(shade),
        },
        draw,
    )
}

fn draw(frame: &Frame, canvas: &mut Canvas, size: Size) {
    let (width, height) = (size.width, size.height);
    let mut block = |x: f32, y: f32, width: f32, height: f32, color: Color| {
        canvas.draw_rect(
            Rect::from_origin_size(
                Offset::new(x, y),
                Size::new(width.max(0.0), height.max(0.0)),
            ),
            &Paint::new().color(color).anti_alias(false),
        );
    };
    let (inner_width, inner_height) = (
        2.0f32.mul_add(-PIXEL, width),
        2.0f32.mul_add(-PIXEL, height),
    );
    block(PIXEL, PIXEL, inner_width, inner_height, frame.fill);
    if let Some(shade) = frame.shade {
        let (right, bottom) = (
            2.0f32.mul_add(-PIXEL, width),
            2.0f32.mul_add(-PIXEL, height),
        );
        block(PIXEL, bottom, inner_width, PIXEL, shade);
        block(right, PIXEL, PIXEL, inner_height, shade);
    }
    block(PIXEL, 0.0, inner_width, PIXEL, frame.line);
    block(PIXEL, height - PIXEL, inner_width, PIXEL, frame.line);
    block(0.0, PIXEL, PIXEL, inner_height, frame.line);
    block(width - PIXEL, PIXEL, PIXEL, inner_height, frame.line);
}

/// A line of [`lettering`].
#[must_use]
pub fn words(text: impl Into<String>, color: Color, size: f32) -> Text {
    Text::new(text).style(lettering(color, size).line_height_multiplier(1.5))
}

/// A picture made of squares.
///
/// Each letter of a row is the number of a colour, and anything else is
/// clear.
#[must_use]
pub fn sprite(rows: &'static [&'static str], colors: &[Color], size: Size) -> Widget {
    let picture = Sprite {
        rows,
        colors: colors.to_vec(),
    };
    drawing(size, picture, draw_sprite)
}

#[derive(PartialEq)]
struct Sprite {
    rows: &'static [&'static str],
    colors: Vec<Color>,
}

fn draw_sprite(sprite: &Sprite, canvas: &mut Canvas, size: Size) {
    let columns = sprite.rows.iter().map(|row| row.len()).max().unwrap_or(1);
    let wide = size.width / position(columns).max(1.0);
    let high = size.height / position(sprite.rows.len()).max(1.0);
    for (y, row) in sprite.rows.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            let number = letter.to_digit(10);
            let number = number.and_then(|number| usize::try_from(number).ok());
            let Some(color) = number.and_then(|number| sprite.colors.get(number)) else {
                continue;
            };
            let square = Rect::from_origin_size(
                Offset::new(position(x) * wide, position(y) * high),
                Size::new(wide, high),
            );
            let paint = Paint::new().color(*color).anti_alias(false);
            canvas.draw_rect(square, &paint);
        }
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
