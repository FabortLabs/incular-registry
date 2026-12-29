# Scale letter text

Text whose letters grow under the pointer.

```sh
cargo incular add eldoraui/scale_letter_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, pointer, theme

## Usage

```rust
use crate::ui::eldoraui::scale_letter_text::ScaleLetterText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScaleLetterText::new("Touch me").into()
}
```

## ui/eldoraui/scale_letter_text.rs

```rust
//! Text whose letters grow under the pointer.

use super::super::{
    letters::{letters, places, spoken},
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ScaleLetterText {
    text: String,
    size: f32,
    grown: f32,
}

impl ScaleLetterText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 44.0,
            grown: 1.5,
        }
    }

    /// Defaults to 44.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How many times as large the nearest letter gets. Defaults to 1.5.
    #[must_use]
    pub const fn grown(mut self, times: f32) -> Self {
        self.grown = times;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.3;
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let letters = letters(&self.text);
        let places = places(&letters, self.size, &style);
        let (reach, more) = (self.size * 1.5, self.grown - 1.0);
        let drawn = following(move |at| {
            let drawn = letters.iter().enumerate().map(|(index, letter)| {
                let (from, to) = (places[index], places[index + 1]);
                let near = at.map_or(0.0, |at| {
                    1.0 - ((at.x - f32::midpoint(from, to)).abs() / reach).min(1.0)
                });
                let scale = near.mul_add(more, 1.0);
                let letter: Widget = SizedBox::new()
                    .width(to - from)
                    .height(height)
                    .child(
                        OverflowBox::new(
                            Text::new(letter.clone())
                                .style(style.clone())
                                .max_lines(Some(1)),
                        )
                        .max_width(f32::INFINITY),
                    )
                    .into();
                // It grows from the line that it stands on.
                let grown = glide(1.0, scale, Duration::from_millis(120), move |scale| {
                    Transform::scale(scale, letter.clone())
                        .alignment(Alignment::BOTTOM_CENTER)
                        .into()
                });
                Positioned::new(grown).left(from)
            });
            SizedBox::new()
                .width(places.last().copied().unwrap_or_default())
                .height(height)
                .child(Stack::new(drawn).clip_behavior(Clip::None))
                .into()
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<ScaleLetterText> for Widget {
    fn from(value: ScaleLetterText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
