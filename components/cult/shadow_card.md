# Shadow card

A card as thick as a slab, with a sunset of large pixels on it.

```sh
cargo incular add cult/shadow_card
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, theme

## Usage

```rust
use crate::ui::cult::shadow_card::ShadowCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    ShadowCard::new("Field notes from the coast", "ISSUE 12", || {}).into()
}
```

## Examples

### Colors

```rust
use crate::ui::{cult::shadow_card::ShadowCard, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    let colors = [0xc7_d2_fe, 0xba_e6_fd, 0x60_a5_fa, 0xa7_f3_d0].map(hex);
    ShadowCard::new("Letters from the north", "ISSUE 13", || {})
        .colors(colors)
        .into()
}
```

## ui/cult/shadow_card.rs

```rust
//! A card as thick as a slab, with a sunset of large pixels on it.

use super::super::{
    drawing::filling,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{config::StackFit, prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc};

/// Fills its width, 340 at most. It sinks when it is pressed.
#[derive(Clone)]
pub struct ShadowCard {
    title: String,
    side: String,
    colors: [Color; 4],
    on_press: Rc<dyn Fn()>,
}

impl ShadowCard {
    /// `side` stands upright along the edge.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        side: impl Into<String>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            side: side.into(),
            colors: [0xe8_d0_e0, 0xdc_c0_c8, 0xcc_88_90, 0xff_f4_90].map(hex),
            on_press: Rc::new(on_press),
        }
    }

    /// At the top left, the top right, the bottom left and the bottom right.
    #[must_use]
    pub const fn colors(mut self, colors: [Color; 4]) -> Self {
        self.colors = colors;
        self
    }
}

const HEIGHT: f32 = 400.0;
const THICK: f32 = 14.0;

#[derive(PartialEq)]
struct Pixels([Color; 4]);

fn draw(pixels: &Pixels, canvas: &mut Canvas, size: Size) {
    const SIDE: u8 = 10;
    let [near, far, low, last] = pixels.0;
    let count = f32::from(SIDE);
    let cell = Size::new(size.width / count, size.height / count);
    for row in 0..SIDE {
        for column in 0..SIDE {
            let (x, y) = (f32::from(column), f32::from(row));
            let (across, down) = (x / (count - 1.0), y / (count - 1.0));
            let left = near.lerp_unclamped(low, down);
            let right = far.lerp_unclamped(last, down);
            // Darker in the middle, as if it was a valley.
            let valley = (across - 0.45).abs().mul_add(-2.0, 1.0).max(0.0) * 0.22;
            let color = left.lerp_unclamped(right, across * across);
            let color = color.lerp_unclamped(hex(0x7a_30_38), valley * down);
            // Half a pixel more, so that no seam shows.
            let area = Rect::from_origin_size(
                Offset::new(x * cell.width, y * cell.height),
                Size::new(cell.width + 0.5, cell.height + 0.5),
            );
            canvas.draw_rect(area, &Paint::new().color(color));
        }
    }
}

#[derive(PartialEq)]
struct Slab([Color; 2]);

/// The side and the bottom of the slab.
fn draw_slab(slab: &Slab, canvas: &mut Canvas, size: Size) {
    let (right, bottom) = (size.width - THICK, size.height - THICK);
    let mut face = |points: [(f32, f32); 4], color: Color| {
        let points = points.map(|(x, y)| Offset::new(x, y));
        let mut path = Path::builder();
        path.add_polygon(&points, true);
        let path = Arc::new(path.build());
        canvas.draw_path(path, &Paint::new().color(color), FillRule::NonZero);
    };
    let corner = (size.width, size.height);
    face(
        [(right, 0.0), (size.width, THICK), corner, (right, bottom)],
        slab.0[0],
    );
    face(
        [(0.0, bottom), (right, bottom), corner, (THICK, size.height)],
        slab.0[1],
    );
}

impl From<ShadowCard> for Widget {
    fn from(value: ShadowCard) -> Self {
        let (title, side, colors) = (value.title.clone(), value.side, value.colors);
        let on_press = value.on_press;
        let card = Pressable::new(value.title, move |_, state| {
            let ink = hex(0x1c_19_17);
            let title = Text::new(title.clone())
                .style(Theme::title(ink).font_size(26.0).line_height(Some(1.1)));
            let side = Text::new(side.clone())
                .style(Theme::mono(Theme::small(ink)).font_size(11.0))
                .max_lines(Some(1));
            let face = Stack::new([
                filling(Pixels(colors), draw),
                Positioned::new(title)
                    .left(24.0)
                    .right(48.0)
                    .bottom(24.0)
                    .into(),
                Positioned::new(RotatedBox::new(3, side))
                    .right(16.0)
                    .top(20.0)
                    .into(),
            ])
            .fit(StackFit::Expand);
            let sunk = if state.pressed { THICK / 2.0 } else { 0.0 };
            // The slab is as the lower left corner, in the shade.
            let sides = [0.55, 0.7].map(|shade| colors[2].lerp_unclamped(Color::BLACK, shade));
            Stack::new([
                filling(Slab(sides), draw_slab),
                Positioned::new(face)
                    .left(sunk)
                    .top(sunk)
                    .right(THICK - sunk)
                    .bottom(THICK - sunk)
                    .into(),
            ])
            .fit(StackFit::Expand)
            .into()
        })
        .radius(2.0)
        .on_press(move || on_press());
        ConstrainedBox::new(Constraints::new(0.0, 340.0, HEIGHT, HEIGHT), card).into()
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
