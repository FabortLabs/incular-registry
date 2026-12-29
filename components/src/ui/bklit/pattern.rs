//! Repeated lines, dots and shapes that fill a place, such as a part of a
//! chart.

use super::super::{
    drawing::{filling, square, stroke},
    theme::Theme,
};
use incular::{painting::ClipOp, prelude::*, rendering::FillRule};
use std::{f32::consts::PI, sync::Arc};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Pattern {
    /// Lines that rise to the right.
    #[default]
    Rising,
    /// Lines that fall to the right.
    Falling,
    /// Both of them.
    Crossed,
    Horizontal,
    Vertical,
    Grid,
    Dots,
    Rings,
    Waves,
    Hexagons,
}

/// The places from `from` to `to`, `gap` apart. They are the same for places
/// that touch, so that patterns go on across them.
fn steps(from: f32, to: f32, gap: f32) -> impl Iterator<Item = f32> + Clone {
    let gap = gap.max(1.0);
    let first = (from / gap).floor() * gap;
    let next = move |at: &f32| Some(at + gap);
    std::iter::successors(Some(first), next).take_while(move |at| *at <= to + gap)
}

/// Fills `place` with `pattern`, whose parts are `gap` apart.
pub fn fill(canvas: &mut Canvas, place: Rect, pattern: Pattern, gap: f32, color: Color) {
    let (left, top) = (place.origin.x, place.origin.y);
    let (right, bottom) = (left + place.size.width, top + place.size.height);
    if place.size.width <= 0.0 || place.size.height <= 0.0 {
        return;
    }
    let line = stroke(color, 1.0);
    canvas.save();
    canvas.clip_rect(place, ClipOp::Intersect, true);
    let mut slanted = |rising: bool| {
        // Each is found by where it would be at a height of 0.
        let far = |x: f32, y: f32| if rising { x + y } else { x - y };
        let ends = [
            far(left, top),
            far(left, bottom),
            far(right, top),
            far(right, bottom),
        ];
        let from = ends.into_iter().fold(f32::INFINITY, f32::min);
        let to = ends.into_iter().fold(f32::NEG_INFINITY, f32::max);
        for at in steps(from, to, gap * std::f32::consts::SQRT_2) {
            let x = |y: f32| if rising { at - y } else { at + y };
            canvas.draw_line(
                Offset::new(x(top), top),
                Offset::new(x(bottom), bottom),
                &line,
            );
        }
    };
    match pattern {
        Pattern::Rising => slanted(true),
        Pattern::Falling => slanted(false),
        Pattern::Crossed => {
            slanted(true);
            slanted(false);
        }
        Pattern::Horizontal | Pattern::Vertical | Pattern::Grid => {
            if pattern != Pattern::Vertical {
                for y in steps(top, bottom, gap) {
                    canvas.draw_line(Offset::new(left, y), Offset::new(right, y), &line);
                }
            }
            if pattern != Pattern::Horizontal {
                for x in steps(left, right, gap) {
                    canvas.draw_line(Offset::new(x, top), Offset::new(x, bottom), &line);
                }
            }
        }
        Pattern::Dots | Pattern::Rings => {
            let dot = Paint::new().color(color);
            let (radius, paint) = if pattern == Pattern::Dots {
                (1.0, &dot)
            } else {
                (gap * 0.3, &line)
            };
            for y in steps(top, bottom, gap) {
                for x in steps(left, right, gap) {
                    canvas.draw_oval(square(Offset::new(x, y), radius), paint);
                }
            }
        }
        Pattern::Waves => {
            for y in steps(top, bottom, gap) {
                let mut wave = Path::builder();
                let height = |x: f32| (x * PI / gap).sin().mul_add(gap * 0.25, y);
                wave.move_to(Offset::new(left, height(left)));
                for x in steps(left, right, gap / 6.0) {
                    wave.line_to(Offset::new(x, height(x)));
                }
                canvas.draw_path(Arc::new(wave.build()), &line, FillRule::NonZero);
            }
        }
        Pattern::Hexagons => hexagons(canvas, place, gap, &line),
    }
    canvas.restore();
}

/// Each draws its three upper sides, and the others belong to its neighbours.
fn hexagons(canvas: &mut Canvas, place: Rect, gap: f32, line: &Paint) {
    let half = gap / 2.0;
    let side = gap / 3.0f32.sqrt();
    let (left, top) = (place.origin.x, place.origin.y);
    let rows = steps(top, top + place.size.height, side * 3.0);
    for row in rows.flat_map(|y| [(y, 0.0), (side.mul_add(1.5, y), half)]) {
        let (y, shift) = row;
        for x in steps(left - gap, left + place.size.width, gap) {
            let x = x + shift;
            let corners = [
                Offset::new(x - half, y + side / 2.0),
                Offset::new(x - half, y - side / 2.0),
                Offset::new(x, y - side),
                Offset::new(x + half, y - side / 2.0),
            ];
            for ends in corners.windows(2) {
                if let [from, to] = ends {
                    canvas.draw_line(*from, *to, line);
                }
            }
        }
    }
}

/// A pattern as large as its parent. It is only decoration.
#[derive(Clone, Copy, Debug)]
pub struct PatternFill {
    pattern: Pattern,
    gap: f32,
    color: Option<Color>,
}

impl PatternFill {
    #[must_use]
    pub const fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            gap: 8.0,
            color: None,
        }
    }

    /// How far apart the parts are. Defaults to 8.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Defaults to the color of borders.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl From<PatternFill> for Widget {
    fn from(value: PatternFill) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).input);
            let given = (value.pattern, value.gap, color);
            filling(given, |&(pattern, gap, color), canvas, size| {
                let place = Rect::from_origin_size(Offset::ZERO, size);
                fill(canvas, place, pattern, gap, color);
            })
        })
        .into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
