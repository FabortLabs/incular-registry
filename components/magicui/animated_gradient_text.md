# Animated gradient text

Text whose colours flow from one end to the other.

```sh
cargo incular add magicui/animated_gradient_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::magicui::animated_gradient_text::AnimatedGradientText;
use incular::prelude::*;

pub fn preview() -> Widget {
    AnimatedGradientText::new("Introducing colour").into()
}
```

## Examples

### Aurora

With the colours of the northern lights.

```rust
use crate::ui::{magicui::animated_gradient_text::AnimatedGradientText, theme::hex};
use incular::prelude::*;

pub fn aurora() -> Widget {
    AnimatedGradientText::new("Northern lights")
        .colors([
            hex(0xff_00_80),
            hex(0x79_28_ca),
            hex(0x00_70_f3),
            hex(0x38_bd_f8),
        ])
        .size(44.0)
        .into()
}
```

## ui/magicui/animated_gradient_text.rs

```rust
//! Text whose colours flow from one end to the other.

use super::super::{
    letters::{spoken, tinted},
    motion::Looping,
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient, TileMode},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug)]
pub struct AnimatedGradientText {
    text: String,
    colors: Rc<[Color]>,
    size: f32,
    period: Duration,
}

impl AnimatedGradientText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            colors: Rc::new([hex(0xff_aa_40), hex(0x9c_40_ff)]),
            size: 24.0,
            period: Duration::from_secs(6),
        }
    }

    /// The colours. The first one follows the last.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long a colour takes to come back to its place.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

impl From<AnimatedGradientText> for Widget {
    fn from(value: AnimatedGradientText) -> Self {
        let style = TextStyle::new()
            .font_size(value.size)
            .font_weight(FontWeight::BOLD)
            .color(Color::BLACK);
        let text = Text::new(value.text.clone()).style(style);
        let colors: Vec<Color> = value
            .colors
            .iter()
            .chain(value.colors.first())
            .copied()
            .collect();
        let flowing = Looping::new(value.period, move |phase| {
            let colors = colors.clone();
            tinted(text.clone(), move |size| {
                // Three times as wide as the text, so that it changes slowly.
                let whole = size.width * 3.0;
                let start = -phase * whole;
                let mut gradient = LinearGradient::new(
                    Offset::new(start, 0.0),
                    Offset::new(start + whole, size.height),
                    GradientStops::even(&colors),
                );
                gradient.tile_mode = TileMode::Repeated;
                gradient
            })
        });
        spoken(value.text, flowing)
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
