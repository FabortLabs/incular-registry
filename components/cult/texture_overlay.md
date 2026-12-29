# Texture overlay

A fine pattern over something, such as paper, halftone or a weave.

```sh
cargo incular add cult/texture_overlay
```

- Works with incular 0.1.6
- Also adds: drawing

## Usage

```rust
use crate::ui::{
    cult::texture_overlay::{OverlayTexture, TextureOverlay},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    use OverlayTexture as T;
    let textures = [
        ("Dots", T::Dots),
        ("Grid", T::Grid),
        ("Crosshatch", T::Crosshatch),
        ("Diagonal", T::Diagonal),
        ("Scattered", T::ScatteredDots),
        ("Halftone", T::Halftone),
        ("Triangles", T::Triangles),
        ("Chevrons", T::Chevrons),
        ("Paper", T::PaperGrain),
        ("Rows", T::HorizontalLines),
        ("Columns", T::VerticalLines),
    ];
    let tiles = textures.map(|(name, texture)| {
        let tile = Container::new()
            .width(100.0)
            .height(64.0)
            .color(hex(0xf6_c4_4d));
        let name = Builder::new(move |context| {
            let style = Theme::small(Theme::of(context).muted_foreground);
            Text::new(name).style(style).into()
        });
        Column::new([
            Widget::from(TextureOverlay::new(texture, tile)),
            name.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0)
    });
    Wrap::new(tiles).spacing(12.0).run_spacing(12.0).into()
}

/// Color
pub fn color() -> Widget {
    let card = Container::new()
        .height(120.0)
        .color(hex(0x1e_29_3b))
        .alignment(Alignment::CENTER)
        .child(Text::new("Night shift").style(Theme::title(Color::WHITE)));
    TextureOverlay::new(OverlayTexture::Halftone, card)
        .color(Color::rgba(255, 255, 255, 28))
        .into()
}
```

## Examples

### Color

```rust
use crate::ui::{
    cult::texture_overlay::{OverlayTexture, TextureOverlay},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn color() -> Widget {
    let card = Container::new()
        .height(120.0)
        .color(hex(0x1e_29_3b))
        .alignment(Alignment::CENTER)
        .child(Text::new("Night shift").style(Theme::title(Color::WHITE)));
    TextureOverlay::new(OverlayTexture::Halftone, card)
        .color(Color::rgba(255, 255, 255, 28))
        .into()
}
```

## ui/cult/texture_overlay.rs

```rust
//! A fine pattern over something, such as paper, halftone or a weave.

use super::super::drawing::{fade, middles, over, scatter, stroke};
use incular::{
    prelude::*,
    rendering::{ClipOp, FillRule},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OverlayTexture {
    #[default]
    Dots,
    Grid,
    Crosshatch,
    Diagonal,
    ScatteredDots,
    Halftone,
    Triangles,
    Chevrons,
    PaperGrain,
    HorizontalLines,
    VerticalLines,
}

/// Lies over `child` and lets the pointer through.
#[derive(Clone)]
pub struct TextureOverlay {
    child: Widget,
    texture: OverlayTexture,
    color: Color,
}

impl TextureOverlay {
    #[must_use]
    pub fn new(texture: OverlayTexture, child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            texture,
            color: fade(Color::BLACK, 0.25),
        }
    }

    /// Defaults to a faint black.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

#[derive(PartialEq)]
struct Pattern {
    texture: OverlayTexture,
    color: Color,
}

fn draw(pattern: &Pattern, canvas: &mut Canvas, size: Size) {
    let fill = Paint::new().color(pattern.color);
    let line = stroke(pattern.color, 1.0);
    canvas.save();
    let area = Rect::from_origin_size(Offset::ZERO, size);
    canvas.clip_rect(area, ClipOp::Intersect, true);
    match pattern.texture {
        OverlayTexture::Dots => dots(canvas, size, 8.0, 1.0, &fill),
        OverlayTexture::Halftone => {
            dots(canvas, size, 10.0, 2.4, &fill);
            canvas.translate(5.0, 5.0);
            dots(canvas, size, 10.0, 1.4, &fill);
        }
        OverlayTexture::Grid => {
            across(canvas, size, 12.0, &line);
            down(canvas, size, 12.0, &line);
        }
        OverlayTexture::HorizontalLines => across(canvas, size, 4.0, &line),
        OverlayTexture::VerticalLines => down(canvas, size, 4.0, &line),
        OverlayTexture::Diagonal => slanted(canvas, size, 8.0, 1.0, &line),
        OverlayTexture::Crosshatch => {
            slanted(canvas, size, 6.0, 1.0, &line);
            slanted(canvas, size, 6.0, -1.0, &line);
        }
        OverlayTexture::ScatteredDots => {
            for (row, y) in (0_u16..).zip(middles(size.height, 9.0)) {
                for (column, x) in (0_u16..).zip(middles(size.width, 9.0)) {
                    let seed = row.wrapping_mul(131).wrapping_add(column.wrapping_mul(7)) % 4096;
                    let away = |seed| (scatter(seed) - 0.5) * 8.0;
                    let at = Offset::new(x + away(seed), y + away(seed + 1));
                    canvas.draw_circle(at, 0.9, &fill);
                }
            }
        }
        OverlayTexture::PaperGrain => {
            for (row, y) in (0_u16..).zip(middles(size.height, 3.0)) {
                for (column, x) in (0_u16..).zip(middles(size.width, 7.0)) {
                    let seed = row.wrapping_mul(197).wrapping_add(column.wrapping_mul(13)) % 8192;
                    let length = scatter(seed) * 6.0;
                    let from = Offset::new(scatter(seed + 1).mul_add(4.0, x), y);
                    let faint = scatter(seed + 2) * 0.6;
                    let fibre = stroke(fade(pattern.color, faint), 0.8);
                    canvas.draw_line(from, Offset::new(from.x + length, y), &fibre);
                }
            }
        }
        OverlayTexture::Triangles => {
            let mut path = Path::builder();
            for y in middles(size.height + 6.0, 12.0) {
                for x in middles(size.width + 6.0, 12.0) {
                    let corners = [(-6.0, 5.0), (0.0, -5.0), (6.0, 5.0)];
                    let corners = corners.map(|(dx, dy)| Offset::new(x + dx, y + dy));
                    path.add_polygon(&corners, true);
                }
            }
            canvas.draw_path(Arc::new(path.build()), &fill, FillRule::NonZero);
        }
        OverlayTexture::Chevrons => {
            let mut path = Path::builder();
            for y in middles(size.height + 8.0, 8.0) {
                path.move_to(Offset::new(0.0, y));
                for (at, x) in (0_u16..).zip(middles(size.width + 12.0, 8.0)) {
                    let rise = if at % 2 == 0 { -5.0 } else { 0.0 };
                    path.line_to(Offset::new(x + 4.0, y + rise));
                }
            }
            canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
        }
    }
    canvas.restore();
}

fn dots(canvas: &mut Canvas, size: Size, gap: f32, radius: f32, paint: &Paint) {
    for y in middles(size.height, gap) {
        for x in middles(size.width, gap) {
            canvas.draw_circle(Offset::new(x, y), radius, paint);
        }
    }
}

fn across(canvas: &mut Canvas, size: Size, gap: f32, paint: &Paint) {
    for y in middles(size.height, gap) {
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), paint);
    }
}

fn down(canvas: &mut Canvas, size: Size, gap: f32, paint: &Paint) {
    for x in middles(size.width, gap) {
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), paint);
    }
}

/// `way` is 1 for lines that fall to the left and -1 for the right.
fn slanted(canvas: &mut Canvas, size: Size, gap: f32, way: f32, paint: &Paint) {
    for at in middles(size.width + size.height, gap) {
        let start = if way > 0.0 { at } else { at - size.height };
        let end = way.mul_add(-size.height, start);
        canvas.draw_line(
            Offset::new(start, 0.0),
            Offset::new(end, size.height),
            paint,
        );
    }
}

impl From<TextureOverlay> for Widget {
    fn from(value: TextureOverlay) -> Self {
        let pattern = Pattern {
            texture: value.texture,
            color: value.color,
        };
        over(value.child, pattern, draw)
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
