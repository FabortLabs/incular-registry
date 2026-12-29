# Scramble in

Text that is typed with a jumble at its end.

```sh
cargo incular add fancy/scramble_in
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::fancy::scramble_in::ScrambleIn;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScrambleIn::new("The signal is clear now").into()
}
```

## Examples

### Another jumble

```rust
use crate::ui::{fancy::scramble_in::ScrambleIn, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

pub fn symbols() -> Widget {
    Builder::new(|context| {
        ScrambleIn::new("Decoding the last message")
            .jumble("<>/\\|#%*+=")
            .ahead(8)
            .each(Duration::from_millis(70))
            .style(Theme::mono(Theme::text(Theme::of(context).foreground)))
            .into()
    })
    .into()
}
```

## ui/fancy/scramble_in.rs

```rust
//! Text that is typed with a jumble at its end.

use super::super::{
    letters::{JUMBLE, letters, run, scrambled, spoken},
    motion::step,
    theme::Theme,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
};
use std::time::Duration;

/// It is typed once, when it is first shown.
#[derive(Clone, Debug)]
pub struct ScrambleIn {
    text: String,
    jumble: String,
    ahead: usize,
    each: Duration,
    style: Option<TextStyle>,
}

impl ScrambleIn {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            jumble: JUMBLE.into(),
            ahead: 3,
            each: Duration::from_millis(45),
            style: None,
        }
    }

    /// The characters of the jumble.
    #[must_use]
    pub fn jumble(mut self, characters: impl Into<String>) -> Self {
        self.jumble = characters.into();
        self
    }

    /// How many letters of jumble there are. Defaults to 3.
    #[must_use]
    pub const fn ahead(mut self, letters: usize) -> Self {
        self.ahead = letters;
        self
    }

    /// The time for each letter. Defaults to 45 milliseconds.
    #[must_use]
    pub const fn each(mut self, each: Duration) -> Self {
        self.each = each;
        self
    }

    /// Defaults to that of titles.
    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let own = || Theme::title(theme.foreground).font_size(28.0);
        let style = self.style.clone().unwrap_or_else(own);
        let faint = style.clone().color(theme.muted_foreground);
        let letters = letters(&self.text);
        let steps = letters.len() + self.ahead;
        let time = self
            .each
            .saturating_mul(u32::try_from(steps.max(1)).unwrap_or(u32::MAX));
        let (jumble, ahead) = (self.jumble.clone(), self.ahead);
        let drawn = run(1.0, time, move |phase| {
            let (typed, _) = step(phase.min(0.9999), steps + 1);
            let typed = if phase >= 1.0 { steps } else { typed };
            let clear = typed.min(letters.len());
            let (clear, rest) = letters.split_at(clear);
            // The jumble comes first, and is caught up with at the end.
            let (jumbled, hidden) = rest.split_at(ahead.min(rest.len()));
            let jumbled = scrambled(&jumbled.concat(), &jumble, 0.0, typed);
            let part = |text: String, style: &TextStyle| TextSpan::new(text).style(style.clone());
            // What is to come keeps its place, so that nothing moves.
            let hidden = part(hidden.concat(), &style.clone().color(Color::TRANSPARENT));
            let parts = [part(clear.concat(), &style), part(jumbled, &faint), hidden];
            RichText::new(TextSpan::empty().style(style.clone()).children(parts)).into()
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<ScrambleIn> for Widget {
    fn from(value: ScrambleIn) -> Self {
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
