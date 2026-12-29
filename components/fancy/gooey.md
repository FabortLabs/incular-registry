# Gooey

Melts shapes together where they come close.

```sh
cargo incular add fancy/gooey
```

- Works with incular 0.1.6

## Usage

```rust
use crate::ui::{drawing::drawing, fancy::gooey::gooey, motion::Looping, theme::hex};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

pub fn preview() -> Widget {
    drops(10.0)
}

fn drops(strength: f32) -> Widget {
    let drops = Looping::new(Duration::from_secs(6), |phase| {
        drawing(Size::new(300.0, 180.0), [phase; 4], draw)
    })
    .still(0.1);
    if strength > 0.0 {
        gooey(strength, drops)
    } else {
        drops.into()
    }
}

fn draw([phase, ..]: &[f32; 4], canvas: &mut Canvas, size: Size) {
    let paint = Paint::new().color(hex(0x7c_3a_ed));
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    canvas.draw_circle(middle, 36.0, &paint);
    for (rounds, start) in [(1.0, 0.0), (1.0, 0.5), (-1.0, 0.25)] {
        let angle = (phase * rounds + start) * TAU;
        let place = Offset::new(
            angle.cos().mul_add(90.0, middle.x),
            (angle * 2.0).sin().mul_add(34.0, middle.y),
        );
        canvas.draw_circle(place, 22.0, &paint);
    }
}
```

## Examples

### Without the effect

```rust
use crate::ui::{drawing::drawing, fancy::gooey::gooey, motion::Looping, theme::hex};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

pub fn without() -> Widget {
    drops(0.0)
}

fn drops(strength: f32) -> Widget {
    let drops = Looping::new(Duration::from_secs(6), |phase| {
        drawing(Size::new(300.0, 180.0), [phase; 4], draw)
    })
    .still(0.1);
    if strength > 0.0 {
        gooey(strength, drops)
    } else {
        drops.into()
    }
}

fn draw([phase, ..]: &[f32; 4], canvas: &mut Canvas, size: Size) {
    let paint = Paint::new().color(hex(0x7c_3a_ed));
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    canvas.draw_circle(middle, 36.0, &paint);
    for (rounds, start) in [(1.0, 0.0), (1.0, 0.5), (-1.0, 0.25)] {
        let angle = (phase * rounds + start) * TAU;
        let place = Offset::new(
            angle.cos().mul_add(90.0, middle.x),
            (angle * 2.0).sin().mul_add(34.0, middle.y),
        );
        canvas.draw_circle(place, 22.0, &paint);
    }
}
```

## ui/fancy/gooey.rs

```rust
//! Melts shapes together where they come close.

use incular::{
    prelude::*,
    rendering::ColorFilter,
    widgets::{ColorFiltered, ImageFiltered},
};

/// `child` is drawn as if it were liquid. It should be nothing but filled
/// shapes: put text over it, because small details melt away.
#[must_use]
pub fn gooey(strength: f32, child: impl Into<Widget>) -> Widget {
    // The blur makes the shapes run into each other, and much more contrast
    // gives them an edge again.
    let mut matrix = [0.0; 20];
    for place in [0, 6, 12] {
        matrix[place] = 1.0;
    }
    matrix[18] = 19.0;
    matrix[19] = -9.0;
    let blurred = ImageFiltered::blur(strength, child);
    ColorFiltered::new(ColorFilter::matrix(matrix), blurred).into()
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
