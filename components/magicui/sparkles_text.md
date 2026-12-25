# Sparkles text

Text with stars that twinkle over it.

```sh
cargo incular add magicui/sparkles_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::magicui::sparkles_text::SparklesText;
use incular::prelude::*;

pub fn preview() -> Widget {
    SparklesText::new("New and shiny").into()
}
```

## Examples

### Gold

```rust
use crate::ui::{magicui::sparkles_text::SparklesText, theme::hex};
use incular::prelude::*;

pub fn gold() -> Widget {
    SparklesText::new("First place")
        .colors(hex(0xfa_cc_15), hex(0xf5_9e_0b))
        .count(16)
        .into()
}
```

## ui/magicui/sparkles_text.rs

```rust
//! Text with stars that twinkle over it.

use super::super::{
    drawing::{fade, over, scatter},
    letters::spoken,
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{f32::consts::PI, sync::Arc, time::Duration};

#[derive(Clone, Debug)]
pub struct SparklesText {
    text: String,
    size: f32,
    count: u16,
    colors: [Color; 2],
}

impl SparklesText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            count: 10,
            colors: [hex(0x9e_7a_ff), hex(0xfe_8b_bb)],
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How many stars there are.
    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    /// Every star has one of these colours.
    #[must_use]
    pub const fn colors(mut self, first: Color, second: Color) -> Self {
        self.colors = [first, second];
        self
    }
}

#[derive(PartialEq)]
struct Stars {
    phase: f32,
    count: u16,
    colors: [Color; 2],
}

/// A star with four points.
fn star(middle: Offset, radius: f32, angle: f32) -> Arc<Path> {
    let mut star = Path::builder();
    let point = |quarter: u8| {
        let (sin, cos) = f32::from(quarter).mul_add(PI / 2.0, angle).sin_cos();
        Offset::new(cos.mul_add(radius, middle.x), sin.mul_add(radius, middle.y))
    };
    star.move_to(point(0));
    for quarter in 1_u8..=4 {
        star.quadratic_to(middle, point(quarter));
    }
    star.close();
    Arc::new(star.build())
}

fn draw(stars: &Stars, canvas: &mut Canvas, size: Size) {
    /// How often a star comes back in one round, each time elsewhere.
    const TURNS: u16 = 5;
    for index in 0..stars.count {
        let own = (stars.phase + scatter(index)).fract() * f32::from(TURNS);
        let turn = (0..TURNS)
            .take_while(|turn| f32::from(*turn) <= own)
            .last()
            .unwrap_or_default();
        let seed = index * TURNS + turn;
        let light = (own.fract() * PI).sin();
        let place = |seed: u16, end: f32| scatter(seed) * end;
        let middle = Offset::new(place(seed, size.width), place(seed ^ 0x1f1f, size.height));
        let radius = light * scatter(seed ^ 0x3e3e).mul_add(6.0, 5.0);
        let color = stars.colors[usize::from(index % 2)];
        let paint = Paint::new().color(fade(color, light));
        let star = star(middle, radius, own.fract() * PI / 2.0);
        canvas.draw_path(star, &paint, FillRule::NonZero);
    }
}

impl From<SparklesText> for Widget {
    fn from(value: SparklesText) -> Self {
        Builder::new(move |context| {
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(Theme::of(context).foreground);
            let text: Self = Text::new(value.text.clone()).style(style).into();
            let (count, colors) = (value.count, value.colors);
            let drawn = Looping::new(Duration::from_secs(8), move |phase| {
                let stars = Stars {
                    phase,
                    count,
                    colors,
                };
                over(text.clone(), stars, draw)
            });
            spoken(value.text.clone(), drawn)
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
