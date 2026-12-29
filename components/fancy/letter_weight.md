# Letter weight

Text whose letters grow bold one by one under the pointer.

```sh
cargo incular add fancy/letter_weight
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/hovering, letters, theme

## Usage

```rust
use crate::ui::fancy::letter_weight::LetterWeight;
use incular::prelude::*;

pub fn preview() -> Widget {
    LetterWeight::new("Hover over me").into()
}
```

## Examples

### From the middle

```rust
use crate::ui::fancy::letter_weight::{LetterOrder, LetterWeight};
use incular::prelude::*;

pub fn middle() -> Widget {
    LetterWeight::new("Hover over me")
        .order(LetterOrder::Middle)
        .into()
}
```

### Random

```rust
use crate::ui::fancy::letter_weight::{LetterOrder, LetterWeight};
use incular::prelude::*;

pub fn random() -> Widget {
    LetterWeight::new("Hover over me")
        .order(LetterOrder::Random)
        .into()
}
```

## ui/fancy/letter_weight.rs

```rust
//! Text whose letters grow bold one by one under the pointer.

use super::{
    super::{
        drawing::scatter,
        letters::{Stagger, letters, position, run, spoken},
        theme::Theme,
    },
    hovering::hovering,
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
};
use std::time::Duration;

/// Which letters change first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LetterOrder {
    #[default]
    First,
    Last,
    Middle,
    Random,
}

impl LetterOrder {
    /// When each of `count` letters has its turn.
    fn turns(self, count: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..count).collect();
        match self {
            Self::First => return order,
            Self::Last => order.reverse(),
            Self::Middle => order.sort_by_key(|place| (place * 2 + 1).abs_diff(count)),
            Self::Random => {
                let chance = |place: &usize| scatter(u16::try_from(*place).unwrap_or(u16::MAX));
                order.sort_by(|one, other| chance(one).total_cmp(&chance(other)));
            }
        }
        let mut turns = vec![0; count];
        for (turn, place) in order.into_iter().enumerate() {
            turns[place] = turn;
        }
        turns
    }
}

/// They grow thin again when the pointer leaves. It needs a font with all
/// weights, such as a variable one.
#[derive(Clone, Debug)]
pub struct LetterWeight {
    text: String,
    size: f32,
    weights: (FontWeight, FontWeight),
    order: LetterOrder,
}

impl LetterWeight {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 40.0,
            weights: (FontWeight::W300, FontWeight::W800),
            order: LetterOrder::First,
        }
    }

    /// The font size. Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Before, and under the pointer. Defaults to 300 and 800.
    #[must_use]
    pub const fn weights(mut self, before: FontWeight, under: FontWeight) -> Self {
        self.weights = (before, under);
        self
    }

    #[must_use]
    pub const fn order(mut self, order: LetterOrder) -> Self {
        self.order = order;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.3)
            .color(theme.foreground);
        let letters = letters(&self.text);
        let turns = self.order.turns(letters.len());
        let stagger = Stagger {
            each: Duration::from_millis(30),
            own: Duration::from_millis(400),
            count: letters.len(),
        };
        let weights = self.weights;
        let drawn = hovering(move |changes| {
            let (letters, turns, style) = (letters.clone(), turns.clone(), style.clone());
            let target = position(changes % 2);
            run(target, stagger.total(), move |phase| {
                let spans = letters.iter().zip(&turns).map(|(letter, turn)| {
                    let weight = weights.0.lerp(&weights.1, stagger.at(phase, *turn));
                    TextSpan::new(letter.clone()).style(style.clone().font_weight(weight))
                });
                RichText::new(TextSpan::empty().style(style.clone()).children(spans)).into()
            })
        });
        spoken(self.text.clone(), drawn)
    }
}

impl From<LetterWeight> for Widget {
    fn from(value: LetterWeight) -> Self {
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
