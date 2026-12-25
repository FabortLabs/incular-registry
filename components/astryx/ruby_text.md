# Ruby text

Text with small notes over its words: how they sound, or what they mean.

```sh
cargo incular add astryx/ruby_text
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::astryx::ruby_text::RubyText;
use incular::prelude::*;

pub fn preview() -> Widget {
    // The Welsh name of a place, with what each word means.
    let words = [
        ("Llyn", "lake"),
        ("y", "of the"),
        ("Fan", "peak"),
        ("Fach", "little"),
    ];
    RubyText::new(words).size(32.0).into()
}
```

## ui/astryx/ruby_text.rs

```rust
//! Text with small notes over its words: how they sound, or what they mean.

use super::super::theme::Theme;
use incular::prelude::*;
use std::rc::Rc;

/// Words, each with the note over it. A note can be empty.
#[derive(Clone, Debug)]
pub struct RubyText {
    words: Rc<[(String, String)]>,
    size: f32,
}

impl RubyText {
    #[must_use]
    pub fn new<W: Into<String>, N: Into<String>>(words: impl IntoIterator<Item = (W, N)>) -> Self {
        let words = words.into_iter();
        Self {
            words: words
                .map(|(word, note)| (word.into(), note.into()))
                .collect(),
            size: 20.0,
        }
    }

    /// How large the words are. Notes are half as large, and at least 10.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let size = (self.size / 2.0).max(10.0);
        let words = self.words.iter().map(|(word, note)| {
            let note = Text::new(note.clone()).style(
                Theme::text(theme.muted_foreground)
                    .font_size(size)
                    .line_height(Some(1.2)),
            );
            let word = Text::new(word.clone()).style(
                Theme::text(theme.foreground)
                    .font_size(self.size)
                    .line_height(Some(1.2)),
            );
            Column::new([
                Widget::from(SizedBox::new().height(size * 1.3).child(note)),
                word.into(),
            ])
            .main_axis_size(MainAxisSize::Min)
        });
        // Read as it is spoken: a word, then its note.
        let said = self.words.iter().map(|(word, note)| {
            if note.is_empty() {
                word.clone()
            } else {
                format!("{word} ({note})")
            }
        });
        let said: Vec<String> = said.collect();
        let words = Wrap::new(words)
            .spacing(self.size * 0.3)
            .run_spacing(self.size * 0.3);
        Semantics::new(words)
            .role(SemanticRole::Text)
            .label(said.join(" "))
            .exclude_semantics(true)
            .container(true)
            .into()
    }
}

impl From<RubyText> for Widget {
    fn from(value: RubyText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
