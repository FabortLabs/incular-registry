# Text morph

Text whose letters move to their places in the next text.

```sh
cargo incular add motionprimitives/text_morph
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::{button::Button, motionprimitives::text_morph::TextMorph};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |saved, _| {
            let (done, signal) = (saved.get(), saved.clone());
            let (text, label) = if done {
                ("Changes saved", "Undo")
            } else {
                ("Save changes", "Save")
            };
            Column::new([
                Widget::from(TextMorph::new(text)),
                Button::new(label)
                    .on_press(move || {
                        signal.set(!done);
                    })
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
        },
    )
}
```

## ui/motionprimitives/text_morph.rs

```rust
//! Text whose letters move to their places in the next text.

use super::super::{
    letters::{letters, places, spoken},
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::time::Duration;

/// Give it another text to see it change.
#[derive(Clone, Debug)]
pub struct TextMorph {
    text: String,
    size: f32,
}

impl TextMorph {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 28.0,
        }
    }

    /// Defaults to 28.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const DURATION: Duration = Duration::from_millis(350);
        let letters = letters(&self.text);
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.3);
        let places = places(&letters, self.size, &style);
        let width = places.last().copied().unwrap_or_default();
        let drawn = letters.iter().zip(&places).enumerate();
        let drawn = drawn.map(|(index, (letter, &goal))| {
            // A letter keeps its name while the text has as many of it.
            let same = letters.iter().take(index);
            let number = same.filter(|other| *other == letter).count();
            let text = Text::new(letter.clone())
                .style(style.clone())
                .max_lines(Some(1));
            let text = Widget::from(text);
            let moving = glide(goal, goal, DURATION, move |x: f32| {
                let text = text.clone();
                let shown = glide(0.0, 1.0, DURATION, move |part| {
                    Opacity::new(part, text.clone()).into()
                });
                Transform::translation(Offset::new(x, 0.0), shown).into()
            });
            let key = ValueKey::new(format!("{letter}{number}"));
            KeyedSubtree::new(key, moving)
        });
        let drawn = Stack::new(drawn).clip_behavior(Clip::None);
        let height = self.size * 1.3;
        let sized = glide(width, width, DURATION, move |width| {
            let drawn = drawn.clone();
            SizedBox::new()
                .width(width)
                .height(height)
                .child(drawn)
                .into()
        });
        spoken(self.text.clone(), sized)
    }
}

impl From<TextMorph> for Widget {
    fn from(value: TextMorph) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
