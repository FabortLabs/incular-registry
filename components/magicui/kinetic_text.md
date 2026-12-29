# Kinetic text

Letters that get heavier near the pointer.

```sh
cargo incular add magicui/kinetic_text
```

- Works with incular 0.1.6
- Also adds: letters, pointer, theme

## Usage

```rust
use crate::ui::magicui::kinetic_text::KineticText;
use incular::prelude::*;

pub fn preview() -> Widget {
    KineticText::new("Heavy metal").into()
}
```

## ui/magicui/kinetic_text.rs

```rust
//! Letters that get heavier near the pointer.

use super::super::{
    letters::{letters, position, spoken},
    pointer::following,
    theme::Theme,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
};

/// The font must have several weights, or be a variable one.
#[derive(Clone, Debug)]
pub struct KineticText {
    text: String,
    size: f32,
    reach: f32,
}

impl KineticText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            reach: 90.0,
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How far from the pointer letters change.
    #[must_use]
    pub const fn reach(mut self, distance: f32) -> Self {
        self.reach = distance.max(1.0);
        self
    }
}

impl From<KineticText> for Widget {
    fn from(value: KineticText) -> Self {
        Builder::new(move |context| {
            let style = TextStyle::new()
                .font_size(value.size)
                .color(Theme::of(context).foreground);
            let (letters, reach) = (letters(&value.text), value.reach);
            // Near enough: letters have different widths.
            let width = value.size * 0.56;
            let drawn = following(move |at| {
                let spans = letters.iter().enumerate().map(|(index, letter)| {
                    let middle = (position(index) + 0.5) * width;
                    let near = at.map_or(0.0, |at| 1.0 - ((at.x - middle).abs() / reach).min(1.0));
                    let weight = FontWeight::W300.lerp(&FontWeight::W900, near);
                    TextSpan::new(letter.clone()).style(style.clone().font_weight(weight))
                });
                RichText::new(TextSpan::empty().style(style.clone()).children(spans)).into()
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
