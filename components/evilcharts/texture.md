# Texture

What bars and areas are filled with.

```sh
cargo incular add evilcharts/texture
```

- Works with incular 0.1.6
- Also adds: drawing

## ui/evilcharts/texture.rs

```rust
//! What bars and areas are filled with.

use super::super::drawing::{fade, middles, stroke};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
};
use std::sync::Arc;

/// Textures tell series apart without their colours, as in print.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Texture {
    #[default]
    Solid,
    /// Fades to the bottom.
    Fading,
    /// Fades to the top.
    Rising,
    /// The left half is lighter.
    Duotone,
    /// The right half is lighter.
    DuotoneReverse,
    /// Lines across.
    Hatched,
    /// Light, with a strong edge at the top.
    Capped,
    /// A pile of blocks.
    Blocks,
    /// Upright lines.
    Lines,
    Dotted,
}

/// Fills `shape`, whose box is `area`.
pub fn fill(canvas: &mut Canvas, shape: Path, area: Rect, color: Color, texture: Texture) {
    let shape = Arc::new(shape);
    let (left, top) = (area.origin.x, area.origin.y);
    let (width, height) = (area.size.width, area.size.height);
    let (right, bottom) = (left + width, top + height);
    let whole = |canvas: &mut Canvas, paint: Paint| {
        canvas.draw_path(shape.clone(), &paint, FillRule::NonZero);
    };
    let gradient = |stops: Vec<(f32, f32)>, end: Offset| {
        let stops = stops.into_iter().map(|(offset, opacity)| GradientStop {
            offset,
            color: fade(color, opacity),
        });
        let stops = GradientStops::new(stops.collect());
        Paint::new().brush(LinearGradient::new(area.origin, end, stops))
    };
    let (below, beside) = (Offset::new(left, bottom), Offset::new(right, top));
    match texture {
        Texture::Solid => return whole(canvas, Paint::new().color(color)),
        Texture::Fading => {
            return whole(canvas, gradient(vec![(0.0, 1.0), (1.0, 0.08)], below));
        }
        Texture::Rising => {
            return whole(canvas, gradient(vec![(0.0, 0.08), (1.0, 1.0)], below));
        }
        Texture::Duotone => {
            let stops = vec![(0.0, 0.45), (0.5, 0.45), (0.5, 1.0), (1.0, 1.0)];
            return whole(canvas, gradient(stops, beside));
        }
        Texture::DuotoneReverse => {
            let stops = vec![(0.0, 1.0), (0.5, 1.0), (0.5, 0.45), (1.0, 0.45)];
            return whole(canvas, gradient(stops, beside));
        }
        Texture::Blocks => {}
        _ => whole(canvas, Paint::new().color(fade(color, 0.2))),
    }
    canvas.save();
    canvas.clip_path(shape, true);
    let line = stroke(color, 1.5);
    let block = |y: f32, height: f32| {
        Rect::from_origin_size(Offset::new(left, y), Size::new(width, height))
    };
    let solid = Paint::new().color(color);
    match texture {
        Texture::Hatched => {
            for at in middles(width + height, 6.0) {
                let (from, to) = (
                    Offset::new(left + at, top),
                    Offset::new(left + at - height, bottom),
                );
                canvas.draw_line(from, to, &line);
            }
        }
        Texture::Capped => canvas.draw_rect(block(top, 3.0), &solid),
        Texture::Blocks => {
            for at in middles(height, 8.0) {
                canvas.draw_rect(block(bottom - at - 3.0, 6.0), &solid);
            }
        }
        Texture::Lines => {
            for at in middles(width, 5.0) {
                let x = left + at;
                canvas.draw_line(Offset::new(x, top), Offset::new(x, bottom), &line);
            }
        }
        Texture::Dotted => {
            for y in middles(height, 6.0) {
                for x in middles(width, 6.0) {
                    canvas.draw_circle(Offset::new(left + x, top + y), 1.2, &solid);
                }
            }
        }
        _ => {}
    }
    canvas.restore();
}

/// What is behind the marks of a chart.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Backdrop {
    /// A line for each number on the axis.
    #[default]
    Rules,
    Nothing,
    Dots,
    Diagonals,
    Crosses,
    Plusses,
    Squares,
}

/// Covers everything, except [`Backdrop::Rules`], which needs a scale.
pub fn backdrop(canvas: &mut Canvas, size: Size, color: Color, backdrop: Backdrop) {
    const GAP: f32 = 16.0;
    let line = stroke(color, 1.0);
    let (width, height) = (size.width, size.height);
    let points =
        || middles(height, GAP).flat_map(move |y| middles(width, GAP).map(move |x| (x, y)));
    match backdrop {
        Backdrop::Rules | Backdrop::Nothing => {}
        Backdrop::Dots => {
            for (x, y) in points() {
                canvas.draw_circle(Offset::new(x, y), 1.0, &Paint::new().color(color));
            }
        }
        Backdrop::Plusses => {
            for (x, y) in points() {
                canvas.draw_line(Offset::new(x - 3.0, y), Offset::new(x + 3.0, y), &line);
                canvas.draw_line(Offset::new(x, y - 3.0), Offset::new(x, y + 3.0), &line);
            }
        }
        Backdrop::Squares => {
            for x in middles(width, GAP) {
                canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, height), &line);
            }
            for y in middles(height, GAP) {
                canvas.draw_line(Offset::new(0.0, y), Offset::new(width, y), &line);
            }
        }
        Backdrop::Diagonals | Backdrop::Crosses => {
            canvas.save();
            let all = Rect::from_origin_size(Offset::ZERO, size);
            canvas.clip_rect(all, incular::rendering::ClipOp::Intersect, true);
            for at in middles(width + height, GAP / 2.0) {
                canvas.draw_line(
                    Offset::new(at, 0.0),
                    Offset::new(at - height, height),
                    &line,
                );
                if backdrop == Backdrop::Crosses {
                    let (from, to) = (width - at, width - at + height);
                    canvas.draw_line(Offset::new(from, 0.0), Offset::new(to, height), &line);
                }
            }
            canvas.restore();
        }
    }
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
