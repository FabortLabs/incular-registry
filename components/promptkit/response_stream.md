# Response stream

An answer that types itself, or fades in word by word, as it comes.

```sh
cargo incular add promptkit/response_stream
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::promptkit::response_stream::ResponseStream;
use incular::prelude::*;

pub fn preview() -> Widget {
    let answer = ResponseStream::new("This answer is typed, one letter after the other.");
    SizedBox::new().width(360.0).child(answer).into()
}
```

## Examples

### Fade

```rust
use crate::ui::promptkit::response_stream::{Appearance, ResponseStream};
use incular::prelude::*;

pub fn fade() -> Widget {
    let answer = ResponseStream::new(
        "This one fades in word by word. No word jumps to the next line on the way.",
    )
    .appearance(Appearance::Fade);
    SizedBox::new().width(360.0).child(answer).into()
}
```

## ui/promptkit/response_stream.rs

```rust
//! An answer that types itself, or fades in word by word, as it comes.

use super::super::{
    drawing::fade,
    letters::{letters, position},
    theme::Theme,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
    widgets::{ExcludeSemantics, TweenAnimationBuilder},
};
use std::{cell::Cell, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Appearance {
    /// Letter by letter.
    #[default]
    Typewriter,
    /// Word by word, each fading in.
    Fade,
}

/// Give it the text so far. When there is more, it goes on from where it is.
#[derive(Clone, Debug)]
pub struct ResponseStream {
    text: String,
    appearance: Appearance,
    each: Option<Duration>,
}

impl ResponseStream {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            appearance: Appearance::default(),
            each: None,
        }
    }

    #[must_use]
    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// The time from one letter or word to the next.
    #[must_use]
    pub fn each(mut self, delay: Duration) -> Self {
        self.each = Some(delay);
        self
    }

    fn pieces(&self) -> Vec<String> {
        match self.appearance {
            Appearance::Typewriter => letters(&self.text),
            Appearance::Fade => self
                .text
                .split_inclusive(char::is_whitespace)
                .map(str::to_owned)
                .collect(),
        }
    }

    fn build(&self, last: &Cell<(usize, Duration)>, theme: &Theme) -> Widget {
        /// How many words fade in at a time.
        const FADING: f32 = 6.0;
        let pieces = self.pieces();
        let usual = match self.appearance {
            Appearance::Typewriter => 15,
            Appearance::Fade => 40,
        };
        let each = self.each.unwrap_or_else(|| Duration::from_millis(usual));
        let (before, _) = last.get();
        if pieces.len() != before {
            let more = u32::try_from(pieces.len().saturating_sub(before)).unwrap_or(u32::MAX);
            last.set((pieces.len(), each.saturating_mul(more.max(1))));
        }
        let fading = match self.appearance {
            Appearance::Typewriter => 0.0,
            Appearance::Fade => FADING,
        };
        let end = position(pieces.len()) + fading;
        let color = theme.foreground;
        let stream = TweenAnimationBuilder::new(end, last.get().1, move |_, shown: f32, _| {
            // What is still to come is there but not seen, so that no word
            // jumps to the next line while it is typed.
            let spans = pieces.iter().enumerate().map(|(index, piece)| {
                let since = shown - position(index);
                let part = if fading > 0.0 {
                    since / fading
                } else {
                    since.floor()
                };
                TextSpan::new(piece.clone()).style(Theme::text(fade(color, part)))
            });
            RichText::new(TextSpan::empty().style(Theme::text(color)).children(spans))
        })
        .begin(0.0)
        .curve(Curve::Linear);
        Semantics::new(ExcludeSemantics::new(stream))
            .label(self.text.clone())
            .into()
    }
}

impl From<ResponseStream> for Widget {
    fn from(value: ResponseStream) -> Self {
        Self::with_mounted_value(
            || Cell::new((0, Duration::ZERO)),
            move |last, context| value.build(last, &Theme::of(context)),
        )
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
