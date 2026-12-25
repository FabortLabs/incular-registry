# Typing animation

Text that types itself, waits, and makes way for the next.

```sh
cargo incular add magicui/typing_animation
```

- Works with incular 0.1.6
- Also adds: motion, theme

## Usage

```rust
use crate::ui::magicui::typing_animation::TypingAnimation;
use incular::prelude::*;

pub fn preview() -> Widget {
    TypingAnimation::new(["Design", "Build", "Ship"]).into()
}
```

## ui/magicui/typing_animation.rs

```rust
//! Text that types itself, waits, and makes way for the next.

use super::super::{motion::Looping, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Assistive technology hears every text at once, and no typing.
#[derive(Clone, Debug)]
pub struct TypingAnimation {
    texts: Rc<[String]>,
    per_character: Duration,
    pause: Duration,
    size: f32,
}

impl TypingAnimation {
    #[must_use]
    pub fn new(texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            texts: texts.into_iter().map(Into::into).collect(),
            per_character: Duration::from_millis(100),
            pause: Duration::from_secs(1),
            size: 24.0,
        }
    }

    /// How long it takes to type one character. Deleting is twice as fast.
    #[must_use]
    pub fn per_character(mut self, duration: Duration) -> Self {
        self.per_character = duration;
        self
    }

    /// How long a finished text stays.
    #[must_use]
    pub fn pause(mut self, pause: Duration) -> Self {
        self.pause = pause;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long each text takes to be typed, read and deleted.
    fn length(&self, text: &str) -> Duration {
        let characters = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        let typing = self.per_character.saturating_mul(characters);
        typing + self.pause + typing / 2
    }

    /// What is on screen `elapsed` after the start.
    #[must_use]
    pub fn at(&self, mut elapsed: Duration) -> &str {
        for text in self.texts.iter() {
            let length = self.length(text);
            if elapsed >= length {
                elapsed -= length;
                continue;
            }
            let deleting = length.saturating_sub(elapsed) * 2;
            let mut shown = Duration::ZERO;
            let end = text.char_indices().find_map(|(index, _)| {
                shown += self.per_character;
                (shown > elapsed || shown > deleting).then_some(index)
            });
            return &text[..end.unwrap_or(text.len())];
        }
        ""
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total: Duration = self.texts.iter().map(|text| self.length(text)).sum();
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(theme.foreground);
        // To those who want less motion, the first text as it is once typed.
        let first = self.texts.first().map_or(Duration::ZERO, |text| {
            self.length(text)
                .saturating_sub(self.length(text).saturating_sub(self.pause) / 3)
                .saturating_sub(self.pause / 2)
        });
        let still = if total.is_zero() {
            0.0
        } else {
            first.div_duration_f32(total)
        };
        let typing = self.clone();
        let line = Looping::new(total.max(Duration::from_millis(1)), move |phase| {
            Text::new(format!("{}|", typing.at(total.mul_f32(phase))))
                .style(style.clone())
                .into()
        })
        .still(still);
        Semantics::new(ExcludeSemantics::new(line))
            .label(self.texts.join(", "))
            .into()
    }
}

impl From<TypingAnimation> for Widget {
    fn from(value: TypingAnimation) -> Self {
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
