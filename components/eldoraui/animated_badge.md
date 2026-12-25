# Animated badge

A badge with a light that runs around its edge.

```sh
cargo incular add eldoraui/animated_badge
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::eldoraui::animated_badge::AnimatedBadge;
use incular::prelude::*;

pub fn preview() -> Widget {
    AnimatedBadge::new("Version 2 is here").into()
}
```

## Examples

### Colours

```rust
use crate::ui::{eldoraui::animated_badge::AnimatedBadge, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    let badges = [
        ("Beta", 0x00f9_7316),
        ("Stable", 0x0022_c55e),
        ("New", 0x00ec_4899),
    ];
    Row::new(badges.map(|(text, color)| AnimatedBadge::new(text).color(hex(color))))
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

## ui/eldoraui/animated_badge.rs

```rust
//! A badge with a light that runs around its edge.

use super::super::{
    drawing::{fade, over, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{sync::Arc, time::Duration};

#[derive(Clone, Debug)]
pub struct AnimatedBadge {
    text: String,
    color: Color,
}

impl AnimatedBadge {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: hex(0x0022_d3ee),
        }
    }

    /// The colour of the light and of the dot.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let dot = Container::new().width(6.0).height(6.0).decoration(
            BoxDecoration::new()
                .color(self.color)
                .border_radius(BorderRadius::circular(3.0)),
        );
        let text = Text::new(self.text.clone())
            .style(Theme::small(theme.foreground))
            .max_lines(Some(1));
        let line = Row::new([Widget::from(dot), text.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let badge: Widget = Container::new()
            .padding(EdgeInsets::symmetric(14.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(999.0)),
            )
            .child(line)
            .into();
        let color = self.color;
        Looping::new(Duration::from_secs(3), move |phase| {
            over(
                badge.clone(),
                Light {
                    phase,
                    color,
                    width: 1.5,
                },
                draw,
            )
        })
        .still(0.1)
        .into()
    }
}

#[derive(PartialEq)]
struct Light {
    /// Where it starts, from 0 to 1.
    phase: f32,
    color: Color,
    width: f32,
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    /// The part of the edge that is lit, in pieces that fade out.
    const PIECES: u8 = 16;
    let edge = Rect::from_origin_size(
        Offset::new(0.5, 0.5),
        Size::new(size.width - 1.0, size.height - 1.0),
    );
    let mut path = Path::builder();
    path.add_rrect(RRect::uniform(edge, edge.size.height / 2.0));
    let Some(way) = path.build().compute_metrics(true).next() else {
        return;
    };
    let length = way.length();
    let piece = length * 0.25 / f32::from(PIECES);
    for index in 0..PIECES {
        let start = f32::from(index)
            .mul_add(piece, light.phase * length)
            .rem_euclid(length);
        let share = (f32::from(index) + 1.0) / f32::from(PIECES);
        let paint = stroke(fade(light.color, share), light.width);
        let part = way.extract_path(start, (start + piece).min(length), true);
        canvas.draw_path(Arc::new(part), &paint, FillRule::NonZero);
    }
}

impl From<AnimatedBadge> for Widget {
    fn from(value: AnimatedBadge) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
