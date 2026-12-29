# Shine border

A border with a light of several colours that wanders over it.

```sh
cargo incular add magicui/shine_border
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{card::Card, magicui::shine_border::ShineBorder};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Join us")
        .description("There is a light on the way around this card.");
    SizedBox::new()
        .width(320.0)
        .child(ShineBorder::new(card))
        .into()
}
```

## Examples

### One colour

```rust
use crate::ui::{card::Card, magicui::shine_border::ShineBorder, theme::hex};
use incular::prelude::*;

pub fn single() -> Widget {
    let card = Card::new()
        .title("New message")
        .description("Ada wrote to you.");
    let shine = ShineBorder::new(card).colors([hex(0x3b_82_f6)]).width(3.0);
    SizedBox::new().width(320.0).child(shine).into()
}
```

## ui/magicui/shine_border.rs

```rust
//! A border with a light of several colours that wanders over it.

use super::super::{
    drawing::{bounds, fade, over},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

#[derive(Clone)]
pub struct ShineBorder {
    child: Widget,
    colors: Rc<[Color]>,
    width: f32,
    period: Duration,
    radius: Option<f32>,
}

impl ShineBorder {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            colors: Rc::new([hex(0xa0_7c_fe), hex(0xfe_8f_b5), hex(0xff_be_7b)]),
            width: 2.0,
            period: Duration::from_secs(10),
            radius: None,
        }
    }

    /// The colours, from the middle of the light outwards.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How long the light takes to come back.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The corner radius of the child. The default is that of a card.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
}

#[derive(PartialEq)]
struct Shine {
    phase: f32,
    colors: Rc<[Color]>,
    width: f32,
    radius: f32,
}

fn draw(shine: &Shine, canvas: &mut Canvas, size: Size) {
    let Some(last) = shine.colors.last() else {
        return;
    };
    let (sin, cos) = (shine.phase * TAU).sin_cos();
    let middle = Offset::new(
        cos.mul_add(0.5, 0.5) * size.width,
        sin.mul_add(0.5, 0.5) * size.height,
    );
    let colors: Vec<Color> = shine
        .colors
        .iter()
        .copied()
        .chain([fade(*last, 0.0)])
        .collect();
    let reach = size.width.max(size.height) * 0.6;
    let light = RadialGradient::new(middle, reach, GradientStops::even(&colors));
    let inset = shine.width / 2.0;
    let paint = Paint::new().brush(light).stroke().stroke_width(shine.width);
    let shape = RRect::uniform(bounds(size, inset), shine.radius - inset);
    canvas.draw_rrect(shape, &paint);
}

impl From<ShineBorder> for Widget {
    fn from(value: ShineBorder) -> Self {
        Builder::new(move |context| {
            let radius = value
                .radius
                .unwrap_or_else(|| Theme::of(context).radius + 4.0);
            let value = value.clone();
            Looping::new(value.period, move |phase| {
                let shine = Shine {
                    phase,
                    colors: value.colors.clone(),
                    width: value.width,
                    radius,
                };
                over(value.child.clone(), shine, draw)
            })
            .into()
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
