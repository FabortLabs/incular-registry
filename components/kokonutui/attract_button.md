# Attract button

A button in a field of iron filings that turn to the pointer.

```sh
cargo incular add kokonutui/attract_button
```

- Works with incular 0.1.6
- Also adds: button, drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{button::Button, kokonutui::attract_button::AttractButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    AttractButton::new(Button::new("Get closer")).into()
}
```

## ui/kokonutui/attract_button.rs

```rust
//! A button in a field of iron filings that turn to the pointer.

use super::super::{
    button::Button,
    drawing::{center, fade, filling, middles, scatter, stroke},
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone)]
pub struct AttractButton {
    button: Button,
    size: Size,
    gap: f32,
}

impl AttractButton {
    #[must_use]
    pub fn new(button: Button) -> Self {
        Self {
            button,
            size: Size::new(340.0, 170.0),
            gap: 15.0,
        }
    }

    /// The size of the field around the button. Defaults to 340 by 170.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The space between the filings. Defaults to 15.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

#[derive(PartialEq)]
struct Filings {
    at: Offset,
    /// How strongly they are pulled, from 0 to 1.
    pull: f32,
    gap: f32,
    color: Color,
}

fn draw(filings: &Filings, canvas: &mut Canvas, size: Size) {
    let gap = filings.gap.max(6.0);
    let middle = center(size);
    let mut seed = 0_u16;
    for y in middles(size.height, gap) {
        for x in middles(size.width, gap) {
            seed = seed.wrapping_add(1);
            let random = |salt: u16| scatter(seed.wrapping_mul(13) ^ salt) - 0.5;
            let at = Offset::new(random(0x21).mul_add(gap, x), random(0x5b).mul_add(gap, y));
            // Fewer and fainter towards the edge of an oval.
            let away = ((at.x - middle.x) / middle.x).hypot((at.y - middle.y) / middle.y);
            if away >= 1.0 {
                continue;
            }
            let (dx, dy) = (filings.at.x - at.x, filings.at.y - at.y);
            let near = (1.0 - dx.hypot(dy) / 150.0).max(0.0) * filings.pull;
            let rest = random(0x77) * 6.3;
            // Turned the short way round: a filing has no front.
            let to = dy.atan2(dx);
            let turn = ((to - rest) * 2.0).sin().atan2(((to - rest) * 2.0).cos()) / 2.0;
            let angle = turn.mul_add(near.sqrt(), rest);
            let half = near.mul_add(2.5, 3.0);
            let (sin, cos) = angle.sin_cos();
            let light = (1.0 - away) * near.mul_add(0.6, 0.4);
            canvas.draw_line(
                Offset::new(cos.mul_add(-half, at.x), sin.mul_add(-half, at.y)),
                Offset::new(cos.mul_add(half, at.x), sin.mul_add(half, at.y)),
                &stroke(fade(filings.color, light), 1.3),
            );
        }
    }
}

impl From<AttractButton> for Widget {
    fn from(value: AttractButton) -> Self {
        following(move |at| {
            let (gap, button, size) = (value.gap, value.button.clone(), value.size);
            let field = Builder::new(move |context| {
                let color = Theme::of(context).foreground;
                let pull = if at.is_some() { 1.0 } else { 0.0 };
                let to = at.unwrap_or_else(|| center(size));
                glide(0.0, pull, Duration::from_millis(300), move |pull| {
                    filling(
                        Filings {
                            at: to,
                            pull,
                            gap,
                            color,
                        },
                        draw,
                    )
                })
            });
            let layers = [
                Self::from(Positioned::fill(IgnorePointer::new(field))),
                Center::new(button).into(),
            ];
            SizedBox::new()
                .width(size.width)
                .height(size.height)
                .child(Stack::new(layers))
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
