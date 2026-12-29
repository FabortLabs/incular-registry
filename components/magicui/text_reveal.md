# Text reveal

A text whose words light up as you scroll.

```sh
cargo incular add magicui/text_reveal
```

- Works with incular 0.1.6
- Also adds: letters, scroll_area, theme

## Usage

```rust
use crate::ui::magicui::text_reveal::TextReveal;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextReveal::new(
        300.0,
        "Scroll here, and every word of this text will light up, one after the other.",
    )
    .into()
}
```

## ui/magicui/text_reveal.rs

```rust
//! A text whose words light up as you scroll.

use super::super::{
    letters::{Split, count, lay_out, position, spoken},
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::prelude::*;

#[derive(Clone, Debug)]
pub struct TextReveal {
    text: String,
    height: f32,
    size: f32,
}

impl TextReveal {
    /// `height` is that of the window the text scrolls in.
    #[must_use]
    pub fn new(height: f32, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            height,
            size: 28.0,
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn words(&self, scroll: &ScrollController, theme: &Theme) -> Widget {
        let scrolled = scroll.offset().max(0.0);
        let lit = scrolled / self.height * position(count(&self.text, Split::Words));
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::BOLD)
            .color(theme.foreground);
        let words = lay_out(&self.text, Split::Words, &style, |index, word| {
            let light = (lit - position(index)).clamp(0.0, 1.0);
            Opacity::new(light.mul_add(0.85, 0.15), word).into()
        });
        // It stays in the middle of the window while the page moves.
        let page = Stack::new([Positioned::new(Center::new(words))
            .left(0.0)
            .right(0.0)
            .top(scrolled.min(self.height))
            .height(self.height)]);
        SizedBox::new().height(self.height * 2.0).child(page).into()
    }
}

impl From<TextReveal> for Widget {
    fn from(value: TextReveal) -> Self {
        Self::with_mounted_value(ScrollController::new, move |scroll, context| {
            let theme = Theme::of(context);
            let (text, scrolled) = (value.clone(), scroll.clone());
            let words = Builder::new(move |_| text.words(&scrolled, &theme));
            SizedBox::new()
                .height(value.height)
                .child(
                    ScrollArea::new(spoken(value.text.clone(), words)).controller(scroll.clone()),
                )
                .into()
        })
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
