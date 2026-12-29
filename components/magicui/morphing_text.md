# Morphing text

Words that melt into each other.

```sh
cargo incular add magicui/morphing_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::magicui::morphing_text::MorphingText;
use incular::prelude::*;

pub fn preview() -> Widget {
    MorphingText::new(["Hello", "Morphing", "Text", "Again"]).into()
}
```

## ui/magicui/morphing_text.rs

```rust
//! Words that melt into each other.

use super::super::{
    letters::spoken,
    motion::{Looping, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::ImageFiltered};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug)]
pub struct MorphingText {
    words: Rc<[String]>,
    size: f32,
    each: Duration,
}

impl MorphingText {
    #[must_use]
    pub fn new(words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            words: words.into_iter().map(Into::into).collect(),
            size: 40.0,
            each: Duration::from_millis(2200),
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long each word takes, the change to the next one included.
    #[must_use]
    pub const fn each(mut self, duration: Duration) -> Self {
        self.each = duration;
        self
    }
}

/// `word`, which is there from 0 to 1.
fn melted(word: &str, style: &TextStyle, there: f32) -> Widget {
    let text = Text::new(word.to_owned()).style(style.clone());
    if there >= 1.0 {
        return text.into();
    }
    let blurred = ImageFiltered::blur((1.0 - there) * style.size * 0.2, text);
    // Each is mostly there halfway, so that the letters seem to flow.
    Opacity::new(there.powf(0.4), blurred).into()
}

impl From<MorphingText> for Widget {
    fn from(value: MorphingText) -> Self {
        /// The part of the time in which a word stays as it is.
        const REST: f32 = 0.5;
        Builder::new(move |context| {
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(Theme::of(context).foreground);
            let words = value.words.clone();
            let count = u32::try_from(words.len().max(1)).unwrap_or(u32::MAX);
            let period = value.each.saturating_mul(count);
            let drawn = Looping::new(period, move |phase| {
                let (index, part) = step(phase, words.len().max(1));
                let change = ((part - REST) / (1.0 - REST)).max(0.0);
                let word = |index: usize| words.get(index % words.len().max(1));
                let old = word(index).map(|word| melted(word, &style, 1.0 - change));
                let new = word(index + 1)
                    .filter(|_| change > 0.0)
                    .map(|word| melted(word, &style, change));
                Stack::new(old.into_iter().chain(new))
                    .alignment(Alignment::CENTER)
                    .into()
            });
            spoken(value.words.join(", "), drawn)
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
