# Icon stack

A stack of leaning cards with an icon on the front one, for empty pages.

```sh
cargo incular add reui/icon_stack
```

- Works with incular 0.1.6
- Also adds: drawing, path_data, theme

## Usage

```rust
use crate::ui::{icons::lucide::BELL, reui::icon_stack::IconStack, vector::vector};
use incular::prelude::*;

pub fn preview() -> Widget {
    IconStack::new(|size, color| vector(BELL, size, color))
        .height(120.0)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/bell`

## ui/reui/icon_stack.rs

```rust
//! A stack of leaning cards with an icon on the front one, for empty pages.

use super::super::{
    drawing::{drawing, fade, stroke},
    path_data::path,
    theme::Theme,
};
use incular::{core::Transform as Lean, prelude::*, rendering::FillRule};
use std::rc::Rc;

/// The front and the side of a card.
const CARD: [&str; 2] = [
    "M42.2538 2.046C41.4408 1.6325 40.3965 1.6677 39.2612 2.2424L7.9616 18.1934C5.3895 19.5039 3.301 23.1064 3.301 26.2322V64.3226C3.301 66.0677 3.9458 67.2943 4.962 67.8199L1.8363 66.229C0.8201 65.7104 0.1753 64.4771 0.1753 62.732V24.6412C0.1753 21.5085 2.2638 17.913 4.8359 16.6024L36.1355 0.6515C37.2778 0.0698 38.322 0.0416 39.128 0.4551L42.2538 2.046Z",
    "M42.2545 2.0456C43.2707 2.5643 43.9155 3.7979 43.9155 5.543V43.6337C43.9155 46.7665 41.827 50.3616 39.2549 51.6722L7.9554 67.6235C6.813 68.2052 5.7687 68.2331 4.9628 67.8196C3.9465 67.301 3.3018 66.0673 3.3018 64.3222V26.2318C3.3018 23.0991 5.3903 19.5036 7.9624 18.193L39.2619 2.2421C40.4043 1.6604 41.4486 1.6321 42.2545 2.0456Z",
];
/// How large the drawing is.
const GRID: Size = Size {
    width: 72.0,
    height: 81.0,
};

#[derive(Clone)]
pub struct IconStack {
    draw: Rc<dyn Fn(f32, Color) -> Widget>,
    height: f32,
}

impl IconStack {
    /// `draw` is given the size and colour of the icon.
    #[must_use]
    pub fn new(draw: impl Fn(f32, Color) -> Widget + 'static) -> Self {
        Self {
            draw: Rc::new(draw),
            height: GRID.height,
        }
    }

    /// Defaults to 81.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let scale = self.height / GRID.height;
        let size = Size::new(GRID.width * scale, self.height);
        let colors = (theme.background, theme.foreground);
        let cards = drawing(size, colors, move |&(paper, ink), canvas, size| {
            canvas.save();
            canvas.scale(size.height / GRID.height);
            for (x, y, strength) in [(0.0, 0.0, 0.4), (13.65, 6.04, 0.6), (27.32, 12.08, 1.0)] {
                canvas.save();
                canvas.translate(x, y);
                for side in CARD {
                    let shape = path(side);
                    let fill = Paint::new().color(paper);
                    canvas.draw_path(shape.clone().into(), &fill, FillRule::NonZero);
                    let line = stroke(fade(ink, 0.35 * strength), 0.75);
                    canvas.draw_path(shape.into(), &line, FillRule::NonZero);
                }
                canvas.restore();
            }
            canvas.restore();
        });
        let icon = 20.0 * scale;
        let drawn = (self.draw)(icon, theme.muted_foreground);
        // It lies on the card: narrower, and leaning like it.
        let turn = Lean::from_coefficients([0.9, -0.44, 0.0, 1.0, 0.0, 0.0]);
        let drawn = Transform::new(turn, drawn).alignment(Alignment::CENTER);
        let place = |share: f32, whole: f32| share.mul_add(whole, -icon / 2.0);
        Stack::new([
            cards,
            Positioned::new(drawn)
                .left(place(0.71, size.width))
                .top(place(0.58, size.height))
                .into(),
        ])
        .into()
    }
}

impl From<IconStack> for Widget {
    fn from(value: IconStack) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
