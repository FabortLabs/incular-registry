# Text rotate

Texts that take turns, letter by letter.

```sh
cargo incular add fancy/text_rotate
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::fancy::text_rotate::TextRotate;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(300.0)
        .child(
            TextRotate::new(["Make it work", "Make it right", "Make it fast"])
                .stay(Duration::from_millis(2200)),
        )
        .into()
}
```

## Examples

### By word

```rust
use crate::ui::{fancy::text_rotate::TextRotate, letters::Split};
use incular::prelude::*;

pub fn words() -> Widget {
    TextRotate::new(["Write it once", "Run it anywhere"])
        .split(Split::Words)
        .into()
}
```

## ui/fancy/text_rotate.rs

```rust
//! Texts that take turns, letter by letter.

use super::super::{
    letters::{Split, Stagger, count, lay_out, position, spoken},
    motion::{Looping, step},
    theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// Assistive technology hears every text at once. Texts keep to one line and
/// start at the same place, so put them at the end of a sentence.
#[derive(Clone, Debug)]
pub struct TextRotate {
    texts: Rc<[String]>,
    split: Split,
    stay: Duration,
    size: f32,
}

impl TextRotate {
    #[must_use]
    pub fn new(texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            texts: texts.into_iter().map(Into::into).collect(),
            split: Split::default(),
            stay: Duration::from_secs(3),
            size: 32.0,
        }
    }

    /// Whether letters or whole words change. The default is letters.
    #[must_use]
    pub fn split(mut self, split: Split) -> Self {
        self.split = split;
        self
    }

    /// How long each text has, with coming and going.
    #[must_use]
    pub fn stay(mut self, duration: Duration) -> Self {
        self.stay = duration.max(Duration::from_millis(1));
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.3)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(theme.foreground);
        let turns = self.texts.len().max(1);
        let period = self
            .stay
            .saturating_mul(u32::try_from(turns).unwrap_or(u32::MAX));
        let value = self.clone();
        let turning = Looping::new(period, move |phase| {
            let (index, turn) = step(phase, turns);
            let text = value.texts.get(index).map_or("", String::as_str);
            value.frame(text, turn, &style)
        })
        .still(0.5 / position(turns));
        spoken(self.texts.join(", "), turning)
    }

    /// `text` when `turn` of its time is over.
    fn frame(&self, text: &str, turn: f32, style: &TextStyle) -> Widget {
        /// The part of its time a text has to come, and again to go.
        const MOVE: f32 = 0.25;
        let count = count(text, self.split);
        let pieces = u32::try_from(count).unwrap_or(u32::MAX).max(1);
        let moving = self.stay.mul_f32(MOVE);
        let stagger = Stagger {
            each: moving / 2 / pieces,
            own: moving / 2,
            count,
        };
        lay_out(text, self.split, style, |index, piece| {
            let come = stagger.at((turn / MOVE).min(1.0), index);
            let go = stagger.at(((turn - 1.0) / MOVE + 1.0).max(0.0), index);
            let place = Offset::new(0.0, 1.0 - come - go);
            ClipRect::new(FractionalTranslation::new(place, piece)).into()
        })
    }
}

impl From<TextRotate> for Widget {
    fn from(value: TextRotate) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
