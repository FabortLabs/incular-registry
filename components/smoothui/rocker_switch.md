# Rocker switch

A switch like the one on a power strip.

```sh
cargo incular add smoothui/rocker_switch
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::rocker_switch::RockerSwitch;
use incular::prelude::*;

pub fn preview() -> Widget {
    RockerSwitch::new("Pump", Signal::new(true)).into()
}
```

## ui/smoothui/rocker_switch.rs

```rust
//! A switch like the one on a power strip.

use super::super::{
    drawing::{bounds, drawing, square, stroke},
    motion::glide,
    pressable::Pressable,
    theme::{hex, mix},
};
use incular::{prelude::*, rendering::FillRule};
use std::time::Duration;

/// `on` is a signal you own. It looks the same in every theme.
#[derive(Clone)]
pub struct RockerSwitch {
    label: String,
    on: Signal<bool>,
}

impl RockerSwitch {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
        }
    }
}

const SIZE: Size = Size {
    width: 84.0,
    height: 136.0,
};

impl From<RockerSwitch> for Widget {
    fn from(value: RockerSwitch) -> Self {
        Builder::new(move |_| {
            let (on, signal) = (value.on.get(), value.on.clone());
            Pressable::new(value.label.clone(), move |_, _| {
                let target = if on { 1.0 } else { -1.0 };
                glide(target, target, Duration::from_millis(200), |tilt| {
                    drawing(SIZE, tilt, draw)
                })
            })
            .radius(18.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Switch).toggled(on))
            .on_press(move || {
                signal.set(!on);
            })
            .into()
        })
        .into()
    }
}

/// `tilt` goes from -1, off, to 1, on. The pressed half leans away, so it is
/// narrower.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "every drawing takes this"
)]
fn draw(tilt: &f32, canvas: &mut Canvas, size: Size) {
    let shaded = |area: Rect, top: Color, bottom: Color| {
        Paint::new().brush(LinearGradient::new(
            area.origin,
            Offset::new(area.origin.x, area.origin.y + area.size.height),
            GradientStops::even(&[top, bottom]),
        ))
    };
    let housing = bounds(size, 0.0);
    let paint = shaded(housing, hex(0x6b_70_78), hex(0x3a_3d_43));
    canvas.draw_rrect(RRect::uniform(housing, 18.0), &paint);
    let well = bounds(size, 8.0);
    let black = Paint::new().color(hex(0x12_13_15));
    canvas.draw_rrect(RRect::uniform(well, 11.0), &black);

    let lit = f32::midpoint(*tilt, 1.0);
    let percent = percent(lit);
    let light = mix(hex(0x5a_5f_68), hex(0xf2_5c_4b), percent);
    let dark = mix(hex(0x3c_40_47), hex(0xc0_2b_1d), percent);
    let face = bounds(size, 13.0);
    let (left, right) = (face.origin.x, face.origin.x + face.size.width);
    let (top, bottom) = (face.origin.y, face.origin.y + face.size.height);
    // How far the corners of the leaning half move in.
    let (in_top, in_bottom) = (tilt.max(0.0) * 5.0, (-tilt).max(0.0) * 5.0);
    let mut path = Path::builder();
    path.move_to(Offset::new(left + in_top, top + in_top));
    path.line_to(Offset::new(right - in_top, top + in_top));
    path.line_to(Offset::new(right - in_bottom, bottom - in_bottom));
    path.line_to(Offset::new(left + in_bottom, bottom - in_bottom));
    path.close();
    let paint = if *tilt > 0.0 {
        shaded(face, dark, light)
    } else {
        shaded(face, light, dark)
    };
    canvas.draw_path(path.build().into(), &paint, FillRule::NonZero);

    let mark = stroke(Color::WHITE, 4.0);
    let middle = size.width / 2.0;
    let shift = tilt * -2.0;
    let line = |y: f32| Offset::new(middle, y + shift);
    canvas.draw_line(line(35.0), line(49.0), &mark);
    let ring = square(line(size.height - 42.0), 8.0);
    canvas.draw_oval(ring, &mark);
}

fn percent(part: f32) -> u8 {
    let mut percent = 0;
    while percent < 100 && f32::from(percent) < part * 100.0 {
        percent += 1;
    }
    percent
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
