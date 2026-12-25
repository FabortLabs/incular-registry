# Vertical cut reveal

Text that rises into view from behind a straight edge, piece by piece.

```sh
cargo incular add fancy/vertical_cut_reveal
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::fancy::vertical_cut_reveal::VerticalCutReveal;
use incular::prelude::*;

pub fn preview() -> Widget {
    VerticalCutReveal::new("Good morning").into()
}
```

## Examples

### From the middle

```rust
use crate::ui::fancy::vertical_cut_reveal::{Start, VerticalCutReveal};
use incular::prelude::*;

pub fn center() -> Widget {
    VerticalCutReveal::new("From the middle")
        .start(Start::Center)
        .into()
}
```

### From the end

```rust
use crate::ui::fancy::vertical_cut_reveal::{Start, VerticalCutReveal};
use incular::prelude::*;

pub fn last() -> Widget {
    VerticalCutReveal::new("From the end")
        .start(Start::Last)
        .into()
}
```

### Downwards

```rust
use crate::ui::fancy::vertical_cut_reveal::VerticalCutReveal;
use incular::prelude::*;

pub fn downwards() -> Widget {
    VerticalCutReveal::new("From above").downwards().into()
}
```

### By word

```rust
use crate::ui::{fancy::vertical_cut_reveal::VerticalCutReveal, letters::Split};
use incular::prelude::*;

pub fn words() -> Widget {
    VerticalCutReveal::new("One word at a time")
        .split(Split::Words)
        .into()
}
```

## ui/fancy/vertical_cut_reveal.rs

```rust
//! Text that rises into view from behind a straight edge, piece by piece.

use super::super::{
    letters::{Split, Stagger, count, lay_out, run, spoken},
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

/// The piece that starts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Start {
    #[default]
    First,
    Last,
    /// The middle one, and then its neighbours on both sides.
    Center,
}

/// Assistive technology hears the text at once.
#[derive(Clone, Debug)]
pub struct VerticalCutReveal {
    text: String,
    split: Split,
    start: Start,
    each: Duration,
    downwards: bool,
    size: f32,
}

impl VerticalCutReveal {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            split: Split::default(),
            start: Start::default(),
            each: Duration::from_millis(25),
            downwards: false,
            size: 32.0,
        }
    }

    /// Whether letters or whole words come in. The default is letters.
    #[must_use]
    pub fn split(mut self, split: Split) -> Self {
        self.split = split;
        self
    }

    #[must_use]
    pub fn start(mut self, start: Start) -> Self {
        self.start = start;
        self
    }

    /// How long after its neighbour each piece starts.
    #[must_use]
    pub fn each(mut self, delay: Duration) -> Self {
        self.each = delay;
        self
    }

    /// Comes down from the top instead of up from the bottom.
    #[must_use]
    pub fn downwards(mut self) -> Self {
        self.downwards = true;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let count = count(&self.text, self.split);
        let stagger = Stagger {
            each: self.each,
            own: Duration::from_millis(500),
            count,
        };
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.3)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(theme.foreground);
        let value = self.clone();
        let rising = run(1.0, stagger.total(), move |phase| {
            lay_out(&value.text, value.split, &style, |index, piece| {
                let part = stagger.at(phase, value.start.turn(index, count));
                let below = if value.downwards {
                    part - 1.0
                } else {
                    1.0 - part
                };
                ClipRect::new(FractionalTranslation::new(Offset::new(0.0, below), piece)).into()
            })
        });
        spoken(self.text.clone(), rising)
    }
}

impl Start {
    /// When piece `index` of `count` has its turn, counted from 0.
    #[must_use]
    pub const fn turn(self, index: usize, count: usize) -> usize {
        match self {
            Self::First => index,
            Self::Last => count.saturating_sub(index + 1),
            Self::Center => index.abs_diff(count / 2),
        }
    }
}

impl From<VerticalCutReveal> for Widget {
    fn from(value: VerticalCutReveal) -> Self {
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
