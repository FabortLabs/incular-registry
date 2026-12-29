# Word rotate

Words that take turns, each dropping into the place of the last.

```sh
cargo incular add magicui/word_rotate
```

- Works with incular 0.1.6
- Also adds: motion, theme

## Usage

```rust
use crate::ui::magicui::word_rotate::WordRotate;
use incular::prelude::*;

pub fn preview() -> Widget {
    WordRotate::new(["Fast", "Native", "Yours"]).into()
}
```

## ui/magicui/word_rotate.rs

```rust
//! Words that take turns, each dropping into the place of the last.

use super::super::{
    motion::{Looping, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Assistive technology hears every word at once.
#[derive(Clone, Debug)]
pub struct WordRotate {
    words: Rc<[String]>,
    each: Duration,
    size: f32,
}

impl WordRotate {
    #[must_use]
    pub fn new(words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            words: words.into_iter().map(Into::into).collect(),
            each: Duration::from_millis(2500),
            size: 32.0,
        }
    }

    /// How long each word stays.
    #[must_use]
    pub fn each(mut self, duration: Duration) -> Self {
        self.each = duration.max(Duration::from_millis(1));
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// The part of its turn a word takes to come, and again to go.
        const MOVE: f32 = 0.1;
        let count = u32::try_from(self.words.len()).unwrap_or(u32::MAX).max(1);
        let words = self.words.clone();
        let drop = self.size;
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::BOLD)
            .color(theme.foreground);
        let turning = Looping::new(self.each.saturating_mul(count), move |phase| {
            let (index, turn) = step(phase, words.len());
            // From -1 above its place, to 0 in it, to 1 below it.
            let place = if turn < MOVE {
                turn / MOVE - 1.0
            } else {
                ((turn - 1.0) / MOVE + 1.0).max(0.0)
            };
            let word = words.get(index).cloned().unwrap_or_default();
            Opacity::new(
                1.0 - place.abs(),
                Transform::translation(
                    Offset::new(0.0, place * drop),
                    Text::new(word).style(style.clone()).max_lines(Some(1)),
                ),
            )
            .into()
        })
        .still(0.5 / f32::from(u16::try_from(count).unwrap_or(u16::MAX)));
        Semantics::new(ExcludeSemantics::new(turning))
            .label(self.words.join(", "))
            .into()
    }
}

impl From<WordRotate> for Widget {
    fn from(value: WordRotate) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
