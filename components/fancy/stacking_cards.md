# Stacking cards

Cards that pile up as you scroll, each sliding over the one before.

```sh
cargo incular add fancy/stacking_cards
```

- Works with incular 0.1.6
- Also adds: letters, scroll_area

## Usage

```rust
use crate::ui::{card::Card, fancy::stacking_cards::StackingCards};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = |title: &str, text: &str| Card::new().title(title).description(text);
    let cards = [
        card(
            "Collect",
            "Scroll down, and the next card slides over this one.",
        ),
        card("Sort", "The tops of the others stay in view."),
        card("Share", "This is the last one."),
    ];
    SizedBox::new()
        .width(340.0)
        .child(StackingCards::new(200.0, cards))
        .into()
}
```

## ui/fancy/stacking_cards.rs

```rust
//! Cards that pile up as you scroll, each sliding over the one before.

use super::super::{letters::position, scroll_area::ScrollArea};
use incular::{config::Clip, prelude::*};
use std::rc::Rc;

/// Every card but the last shrinks a little as the next ones cover it, and
/// its top stays in view.
#[derive(Clone)]
pub struct StackingCards {
    height: f32,
    cards: Rc<[Widget]>,
    peek: f32,
}

impl StackingCards {
    /// `height` is that of the pile. The cards fill it but for the tops of
    /// the others.
    #[must_use]
    pub fn new(height: f32, cards: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            height,
            cards: cards.into_iter().map(Into::into).collect(),
            peek: 12.0,
        }
    }

    /// How much of a covered card's top stays in view.
    #[must_use]
    pub fn peek(mut self, peek: f32) -> Self {
        self.peek = peek;
        self
    }

    fn pile(&self, scroll: &ScrollController) -> Widget {
        /// How much a card shrinks for each that covers it.
        const SHRINK: f32 = 0.04;
        let scrolled = scroll.offset().max(0.0);
        let others = position(self.cards.len().saturating_sub(1));
        let card_height = others.mul_add(-self.peek, self.height).max(0.0);
        let cards = self.cards.iter().enumerate().map(|(index, card)| {
            let index = position(index);
            let place = index * self.height;
            // It scrolls up to its place on the pile and stays there.
            let top = index.mul_add(self.peek, scrolled).max(place);
            let covered = ((scrolled - place) / self.height).clamp(0.0, others - index);
            let shrunk = Transform::scale(covered.mul_add(-SHRINK, 1.0), card.clone())
                .alignment(Alignment::TOP_CENTER);
            Positioned::new(shrunk)
                .left(0.0)
                .right(0.0)
                .top(top)
                .height(card_height)
        });
        SizedBox::new()
            .height((others + 1.0) * self.height)
            .child(Stack::new(cards).clip_behavior(Clip::None))
            .into()
    }
}

impl From<StackingCards> for Widget {
    fn from(value: StackingCards) -> Self {
        Self::with_mounted_value(ScrollController::new, move |scroll, _| {
            let (pile, scrolled) = (value.clone(), scroll.clone());
            let pile = Builder::new(move |_| pile.pile(&scrolled));
            SizedBox::new()
                .height(value.height)
                .child(ScrollArea::new(pile).controller(scroll.clone()))
                .into()
        })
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
