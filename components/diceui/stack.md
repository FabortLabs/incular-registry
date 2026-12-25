# Stack

Things on a pile that spreads out when the pointer comes.

```sh
cargo incular add diceui/stack
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{diceui::stack::Stacked, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let messages = [
        ("Ada wrote to you", "Can we meet at noon?"),
        ("Your build is done", "All 212 tests pass."),
        ("Update ready", "It takes a minute."),
        ("Welcome", "Good to have you here."),
    ];
    let cards = messages.map(|(title, text)| {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let words = Column::new([
                Text::new(title).style(Theme::label(theme.card_foreground)),
                Text::new(text).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            Container::new()
                .padding(EdgeInsets::symmetric(16.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius))
                        .box_shadow(Theme::elevation()),
                )
                .child(words)
                .into()
        })
    });
    SizedBox::new()
        .width(300.0)
        .child(Stacked::new(64.0, cards))
        .into()
}
```

## ui/diceui/stack.rs

```rust
//! Things on a pile that spreads out when the pointer comes.

use super::super::{letters::position, motion::glide};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::time::Duration;

/// The first thing is on top. Keyboard focus in the pile spreads it too.
#[derive(Clone)]
pub struct Stacked {
    items: Vec<Widget>,
    height: f32,
    gap: f32,
}

impl Stacked {
    /// Each item is `height` high.
    #[must_use]
    pub fn new(height: f32, items: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            height,
            gap: 8.0,
        }
    }

    /// The space between the items when they are spread out.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    fn pile(&self, spread: f32) -> Widget {
        /// How far an item looks out under the one on it.
        const PEEK: f32 = 10.0;
        /// How many items of the pile are seen.
        const SEEN: f32 = 3.0;
        let count = position(self.items.len());
        let on_pile = |depth: f32| depth.min(SEEN - 1.0) * PEEK;
        let mix = |piled: f32, apart: f32| (apart - piled).mul_add(spread, piled);
        let each = self.height + self.gap;
        let items = self.items.iter().enumerate().rev().map(|(index, item)| {
            let depth = position(index);
            let smaller = depth.min(SEEN).mul_add(-0.05, 1.0);
            let light = if depth < SEEN { 1.0 } else { 0.0 };
            let item = Transform::scale(mix(smaller, 1.0), item.clone());
            let item = Opacity::new(mix(light, 1.0), item);
            Positioned::new(KeyedSubtree::new(ValueKey::new(index), item))
                .left(0.0)
                .right(0.0)
                .top(mix(on_pile(depth), depth * each))
                .height(self.height)
        });
        let last = (count - 1.0).max(0.0);
        let height = mix(on_pile(last), last * each) + self.height;
        let pile = Stack::new(items.collect::<Vec<Positioned>>()).clip_behavior(Clip::None);
        SizedBox::new().height(height).child(pile).into()
    }
}

impl From<Stacked> for Widget {
    fn from(value: Stacked) -> Self {
        Self::with_mounted_value(
            || (Signal::new(false), Signal::new(false)),
            move |(over, focus), _| {
                let spread = if over.get() || focus.get() { 1.0 } else { 0.0 };
                let pile = value.clone();
                let pile = glide(spread, spread, Duration::from_millis(220), move |spread| {
                    pile.pile(spread)
                });
                let (enter, exit, inside) = (over.clone(), over.clone(), focus.clone());
                let pile = Focus::new(pile)
                    .can_request_focus(false)
                    .include_semantics(false)
                    .on_focus_change(move |focused| {
                        inside.set(focused);
                    });
                MouseRegion::new(pile)
                    .on_enter(move |_| {
                        enter.set(true);
                    })
                    .on_exit(move |_| {
                        exit.set(false);
                    })
                    .into()
            },
        )
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
