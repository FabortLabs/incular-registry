# Dot field

A field of dots that make way for the pointer.

```sh
cargo incular add kokonutui/dot_field
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{kokonutui::dot_field::DotField, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::from(Builder::new(|context: &BuildContext<'_>| {
        let words =
            Text::new("Move over the dots").style(Theme::label(Theme::of(context).foreground));
        field(DotField::new(), Center::new(words).into())
    }))
}

fn field(dots: DotField, over: Widget) -> Widget {
    let layers = [
        Positioned::fill(dots),
        Positioned::fill(IgnorePointer::new(over)),
    ];
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new(layers))
        .into()
}
```

## Examples

### Colour and gap

```rust
use crate::ui::{kokonutui::dot_field::DotField, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    let dots = DotField::new()
        .color(hex(0x00a8_55f7))
        .gap(11.0)
        .reach(130.0);
    field(dots, SizedBox::shrink().into())
}

fn field(dots: DotField, over: Widget) -> Widget {
    let layers = [
        Positioned::fill(dots),
        Positioned::fill(IgnorePointer::new(over)),
    ];
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new(layers))
        .into()
}
```

## ui/kokonutui/dot_field.rs

```rust
//! A field of dots that make way for the pointer.

use super::super::{
    drawing::{fade, filling, middles},
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

/// It fills its parent, which must have a size.
#[derive(Clone, Copy, Debug)]
pub struct DotField {
    color: Option<Color>,
    gap: f32,
    reach: f32,
}

impl DotField {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            color: None,
            gap: 16.0,
            reach: 90.0,
        }
    }

    /// Defaults to the colour of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The space between the dots. Defaults to 16.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How far from the pointer the dots move. Defaults to 90.
    #[must_use]
    pub const fn reach(mut self, reach: f32) -> Self {
        self.reach = reach;
        self
    }
}

impl Default for DotField {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq)]
struct Field {
    color: Color,
    gap: f32,
    reach: f32,
    at: Offset,
    /// How strongly the dots are pushed, from 0 to 1.
    push: f32,
}

fn draw(field: &Field, canvas: &mut Canvas, size: Size) {
    let gap = field.gap.max(4.0);
    for y in middles(size.height, gap) {
        for x in middles(size.width, gap) {
            let (dx, dy) = (x - field.at.x, y - field.at.y);
            let away = dx.hypot(dy);
            let near = (1.0 - away / field.reach).max(0.0) * field.push;
            let shift = near * near * field.reach * 0.45 / away.max(1.0);
            let radius = near.mul_add(1.6, 1.1);
            let middle = Offset::new(dx.mul_add(shift, x), dy.mul_add(shift, y));
            let dot = Rect::from_origin_size(
                Offset::new(middle.x - radius, middle.y - radius),
                Size::new(radius * 2.0, radius * 2.0),
            );
            let color = fade(field.color, near.mul_add(0.65, 0.22));
            canvas.draw_oval(dot, &Paint::new().color(color));
        }
    }
}

impl From<DotField> for Widget {
    fn from(value: DotField) -> Self {
        following(move |at| {
            Builder::new(move |context| {
                let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
                let push = if at.is_some() { 1.0 } else { 0.0 };
                let to = at.unwrap_or_default();
                // The place follows at once, the push grows.
                glide(0.0, push, Duration::from_millis(250), move |push| {
                    let field = Field {
                        color,
                        gap: value.gap,
                        reach: value.reach,
                        at: to,
                        push,
                    };
                    filling(field, draw)
                })
            })
            .into()
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
