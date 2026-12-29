# Spinners

Seven more ways to say that something is on its way.

```sh
cargo incular add kibo/spinners
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::kibo::spinners::{KindSpinner, SpinnerKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    let kinds = [
        SpinnerKind::Throbber,
        SpinnerKind::Pinwheel,
        SpinnerKind::Track,
        SpinnerKind::Ellipsis,
        SpinnerKind::Ripple,
        SpinnerKind::Bars,
        SpinnerKind::Infinite,
    ];
    let spinners = kinds.map(|kind| KindSpinner::new("Loading", kind));
    Row::new(spinners)
        .main_axis_size(MainAxisSize::Min)
        .spacing(24.0)
        .into()
}
```

## Examples

### Size and color

```rust
use crate::ui::{
    kibo::spinners::{KindSpinner, SpinnerKind},
    theme::hex,
};
use incular::prelude::*;

pub fn size() -> Widget {
    KindSpinner::new("Loading", SpinnerKind::Infinite)
        .size(72.0)
        .color(hex(0x7c_3a_ed))
        .into()
}
```

## ui/kibo/spinners.rs

```rust
//! Seven more ways to say that something is on its way.

use super::super::{
    drawing::{center, drawing, fade, square, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpinnerKind {
    /// Eight strokes, of which one after the other is dark.
    #[default]
    Throbber,
    Pinwheel,
    /// A part of a ring, on a faint ring.
    Track,
    /// Three dots that jump.
    Ellipsis,
    /// Rings that spread, as on water.
    Ripple,
    Bars,
    /// A light that runs along a lying eight.
    Infinite,
}

/// Holds still for people who ask their system for less motion.
#[derive(Clone, Debug)]
pub struct KindSpinner {
    label: String,
    kind: SpinnerKind,
    size: f32,
    color: Option<Color>,
}

impl KindSpinner {
    /// `label` says what is going on, for assistive technology, such as
    /// "Loading".
    #[must_use]
    pub fn new(label: impl Into<String>, kind: SpinnerKind) -> Self {
        Self {
            label: label.into(),
            kind,
            size: 24.0,
            color: None,
        }
    }

    /// The width and height. Defaults to 24.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Defaults to that of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Turn {
    kind: SpinnerKind,
    phase: f32,
    color: Color,
}

fn draw(turn: &Turn, canvas: &mut Canvas, size: Size) {
    let (middle, side) = (center(size), size.width);
    let (phase, color) = (turn.phase, turn.color);
    let at = |angle: f32, radius: f32| {
        Offset::new(
            angle.cos().mul_add(radius * side, middle.x),
            angle.sin().mul_add(radius * side, middle.y),
        )
    };
    let fill = Paint::new().color(color);
    match turn.kind {
        SpinnerKind::Throbber => {
            for place in 0_u8..8 {
                let share = f32::from(place) / 8.0;
                // In steps, one stroke at a time.
                let away = ((phase * 8.0).floor() / 8.0 - share).rem_euclid(1.0);
                let angle = share * TAU;
                let paint = stroke(fade(color, 0.85_f32.mul_add(-away, 1.0)), side / 12.0);
                canvas.draw_line(at(angle, 0.24), at(angle, 0.42), &paint);
            }
        }
        SpinnerKind::Pinwheel => {
            let line = stroke(color, side / 12.0);
            canvas.draw_circle(middle, side * 0.42, &line);
            for blade in 0_u8..6 {
                let angle = (f32::from(blade) / 6.0 + phase) * TAU;
                let mut path = Path::builder();
                path.move_to(middle)
                    .quadratic_to(at(angle + 0.7, 0.26), at(angle, 0.42));
                canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
            }
        }
        SpinnerKind::Track => {
            let area = square(middle, side * 0.42);
            let width = side / 10.0;
            canvas.draw_arc(area, 0.0, TAU, false, &stroke(fade(color, 0.2), width));
            canvas.draw_arc(area, phase * TAU, TAU * 0.3, false, &stroke(color, width));
        }
        SpinnerKind::Ellipsis => {
            for dot in 0_u8..3 {
                let own = f32::from(dot).mul_add(-0.12, phase).rem_euclid(1.0);
                // Up and down in the first part, then a rest.
                let jump = ((own / 0.6).min(1.0) * TAU / 2.0).sin() * 0.25;
                let x = f32::from(dot).mul_add(side / 3.0, side / 6.0);
                let place = Offset::new(x, jump.mul_add(-side, middle.y));
                canvas.draw_circle(place, side / 11.0, &fill);
            }
        }
        SpinnerKind::Ripple => {
            for ring in [0.0, 0.5] {
                let own = (phase + ring).fract();
                let spread = (1.0 - own).powi(3).mul_add(-0.46, 0.48);
                let paint = stroke(fade(color, 1.0 - own), side / 20.0);
                canvas.draw_circle(middle, spread * side, &paint);
            }
        }
        SpinnerKind::Bars => {
            for bar in 0_u8..3 {
                let own = f32::from(bar).mul_add(-0.18, phase).rem_euclid(1.0);
                let height = own.mul_add(-0.36, 0.92) * side;
                let left = f32::from(bar).mul_add(side / 3.0, side / 24.0);
                let area = Rect::from_origin_size(
                    Offset::new(left, middle.y - height / 2.0),
                    Size::new(side / 4.0, height),
                );
                let paint = Paint::new().color(fade(color, own.mul_add(-0.8, 1.0)));
                canvas.draw_rect(area, &paint);
            }
        }
        SpinnerKind::Infinite => {
            let point = |share: f32| {
                let (sin, cos) = (share * TAU).sin_cos();
                let round = sin.mul_add(sin, 1.0);
                Offset::new(
                    (cos / round).mul_add(side * 0.44, middle.x),
                    (sin * cos / round).mul_add(side * 0.6, middle.y),
                )
            };
            let mut along = |from: f32, pieces: u8, color: Color| {
                let mut path = Path::builder();
                path.move_to(point(from));
                for piece in 1..=pieces {
                    path.line_to(point(f32::from(piece).mul_add(1.0 / 60.0, from)));
                }
                let paint = stroke(color, side / 10.0);
                canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
            };
            along(0.0, 60, fade(color, 0.2));
            along(phase, 22, color);
        }
    }
}

impl From<KindSpinner> for Widget {
    fn from(value: KindSpinner) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            let (kind, side) = (value.kind, value.size);
            let period = match kind {
                SpinnerKind::Ripple | SpinnerKind::Infinite => 1800,
                SpinnerKind::Pinwheel => 1400,
                _ => 900,
            };
            let turning = Looping::new(Duration::from_millis(period), move |phase| {
                drawing(Size::new(side, side), Turn { kind, phase, color }, draw)
            });
            Semantics::new(turning)
                .role(SemanticRole::Status)
                .label(value.label.clone())
                .busy(true)
                .into()
        })
        .into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
