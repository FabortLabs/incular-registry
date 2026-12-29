# Text flip

Letters that turn over one by one when the pointer comes.

```sh
cargo incular add magicui/text_flip
```

- Works with incular 0.1.6
- Also adds: letters, pointer, theme

## Usage

```rust
use crate::ui::magicui::text_flip::TextFlip;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextFlip::new("Point at me").into()
}
```

## ui/magicui/text_flip.rs

```rust
//! Letters that turn over one by one when the pointer comes.

use super::super::{
    letters::{Split, Stagger, count, lay_out, run, spoken},
    pointer::following,
    theme::Theme,
};
use incular::{prelude::*, widgets::KeyedSubtree, widgets::ValueKey};
use std::{f32::consts::PI, time::Duration};

#[derive(Clone, Debug)]
pub struct TextFlip {
    text: String,
    size: f32,
    each: Duration,
}

impl TextFlip {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 36.0,
            each: Duration::from_millis(40),
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long after its neighbour each letter starts.
    #[must_use]
    pub const fn each(mut self, delay: Duration) -> Self {
        self.each = delay;
        self
    }
}

impl From<TextFlip> for Widget {
    fn from(value: TextFlip) -> Self {
        Builder::new(move |context| {
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(Theme::of(context).foreground);
            let stagger = Stagger {
                each: value.each,
                own: Duration::from_millis(450),
                count: count(&value.text, Split::Letters),
            };
            let text = value.text.clone();
            let flipping = following(move |at| {
                let (text, style) = (text.clone(), style.clone());
                let target = if at.is_some() { 1.0 } else { 0.0 };
                let letters = run(target, stagger.total(), move |phase| {
                    // Back to the start without a second flip.
                    let phase = if target > 0.0 { phase } else { 0.0 };
                    lay_out(&text, Split::Letters, &style, |index, letter| {
                        let turned = stagger.at(phase, index) * PI * 2.0;
                        // Seen from the front, a turning letter gets flat.
                        Transform::scale_non_uniform(1.0, turned.cos(), letter).into()
                    })
                });
                KeyedSubtree::new(ValueKey::new(at.is_some()), letters).into()
            });
            spoken(value.text.clone(), flipping)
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
