# Deck

Cards on a pile, which are thrown to one side or the other.

```sh
cargo incular add kibo/deck
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    kibo::deck::Deck, theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let colors = [
        ("Sunrise", hex(0xfb_70_15)),
        ("Meadow", hex(0x16_a3_4a)),
        ("Harbour", hex(0x25_63_eb)),
        ("Dusk", hex(0x93_33_ea)),
        ("Embers", hex(0xdc_26_26)),
    ];
    let cards = colors.map(|(name, color)| {
        let name = Text::new(name).style(TextStyle::new().font_size(20.0).color(Color::WHITE));
        Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(name)
    });
    let top = Signal::new(0);
    let again = top.clone();
    let again = Button::new("Start again")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            again.set(0);
        });
    Deck::new("Places", Size::new(220.0, 220.0), cards, top)
        .empty(Center::new(again))
        .into()
}
```

## ui/kibo/deck.rs

```rust
//! Cards on a pile, which are thrown to one side or the other.

use super::super::{letters::position, motion::glide};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// Where a card went.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Throw {
    Left,
    Right,
}

type OnThrow = Rc<dyn Fn(usize, Throw)>;

/// Drag the card on top, or press Left or Right while the pile has the focus.
#[derive(Clone)]
pub struct Deck {
    label: String,
    cards: Rc<[Widget]>,
    top: Signal<usize>,
    size: Size,
    empty: Option<Widget>,
    on_throw: Option<OnThrow>,
}

impl Deck {
    /// `top` is the number of the card on top, counted from 0. It is yours,
    /// so that buttons can throw or bring back a card.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        cards: impl IntoIterator<Item = impl Into<Widget>>,
        top: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            cards: cards.into_iter().map(Into::into).collect(),
            top,
            size,
            empty: None,
            on_throw: None,
        }
    }

    /// Shown when all cards are gone.
    #[must_use]
    pub fn empty(mut self, empty: impl Into<Widget>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    /// Called with the number of the card and where it went.
    #[must_use]
    pub fn on_throw(mut self, callback: impl Fn(usize, Throw) + 'static) -> Self {
        self.on_throw = Some(Rc::new(callback));
        self
    }

    fn throw(&self, local: &Local, throw: Throw) {
        let top = self.top.get_untracked();
        if top >= self.cards.len() {
            return;
        }
        local.held.set(None);
        local.went.set(Some((top, throw)));
        self.top.set(top + 1);
        if let Some(on_throw) = &self.on_throw {
            on_throw(top, throw);
        }
    }

    fn build(&self, local: &Local) -> Widget {
        /// How many cards of the pile are seen.
        const SEEN: usize = 3;
        let (top, held, went) = (self.top.get(), local.held.get(), local.went.get());
        let count = self.cards.len();
        // The one that has just gone is still on its way out.
        let gone = went.filter(|(card, _)| *card + 1 == top);
        let last = (top + SEEN).min(count);
        let mut layers: Vec<Widget> = Vec::new();
        if top >= count {
            layers.extend(self.empty.clone());
        }
        for card in (top..last).rev().chain(gone.map(|(card, _)| card)) {
            let Some(shown) = self.cards.get(card) else {
                continue;
            };
            let place = match gone {
                Some((thrown, throw)) if thrown == card => {
                    let far = self.size.width * 1.6;
                    let x = if throw == Throw::Left { -far } else { far };
                    Place::thrown(x, 0.0)
                }
                _ if card == top => held.map_or_else(|| Place::on_pile(0.0), Place::held),
                _ => Place::on_pile(position(card - top)),
            };
            let quick = card == top && held.is_some();
            let time = Duration::from_millis(if quick { 0 } else { 300 });
            let shown: Widget = SizedBox::new()
                .width(self.size.width)
                .height(self.size.height)
                .child(shown.clone())
                .into();
            let from = Place::on_pile(position((card + 1).saturating_sub(top)));
            let shown = glide(from, place, time, move |place: Place| {
                place.build(shown.clone())
            });
            let shown = ExcludeSemantics::new(IgnorePointer::new(shown)).excluding(card != top);
            layers.push(KeyedSubtree::new(ValueKey::new(card), shown).into());
        }
        let pile = Stack::new(layers).clip_behavior(Clip::None);
        SizedBox::new()
            .width(self.size.width)
            .height(self.size.height + 24.0)
            .child(pile)
            .into()
    }

    fn gestures(&self, local: &Local, pile: Widget) -> Widget {
        let (start, slide) = (local.held.clone(), local.held.clone());
        let (cancel, end, deck) = (local.held.clone(), local.clone(), self.clone());
        GestureDetector::new(pile)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_start(move |_| {
                start.set(Some(0.0));
            })
            .on_horizontal_drag_update(move |drag| {
                slide.update(|held| *held = held.map(|held| held + drag.delta.x));
            })
            .on_horizontal_drag_end(move |_| {
                let held = end.held.get_untracked().unwrap_or_default();
                if held.abs() < deck.size.width / 4.0 {
                    end.held.set(None);
                } else if held < 0.0 {
                    deck.throw(&end, Throw::Left);
                } else {
                    deck.throw(&end, Throw::Right);
                }
            })
            .on_horizontal_drag_cancel(move || {
                cancel.set(None);
            })
            .into()
    }
}

#[derive(Clone)]
struct Local {
    /// How far the pointer has moved the card on top.
    held: Signal<Option<f32>>,
    /// The last card that went, and where.
    went: Signal<Option<(usize, Throw)>>,
}

/// Where a card is: moved, turned and made smaller.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    at: Offset,
    turn: f32,
    scale: f32,
    light: f32,
}

impl Place {
    fn on_pile(depth: f32) -> Self {
        Self {
            at: Offset::new(0.0, depth * 12.0),
            turn: 0.0,
            scale: depth.mul_add(-0.05, 1.0),
            light: if depth < 3.0 { 1.0 } else { 0.0 },
        }
    }

    fn held(x: f32) -> Self {
        Self {
            light: 1.0,
            ..Self::thrown(x, 1.0)
        }
    }

    fn thrown(x: f32, light: f32) -> Self {
        Self {
            at: Offset::new(x, 0.0),
            turn: x * 0.0008,
            scale: 1.0,
            light,
        }
    }

    fn build(self, card: Widget) -> Widget {
        let card = Transform::scale(self.scale, card);
        let card = Transform::translation(self.at, Transform::rotation(self.turn, card));
        Opacity::new(self.light.clamp(0.0, 1.0), card).into()
    }
}

impl Lerp for Place {
    fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            at: self.at.lerp(&other.at, t),
            turn: self.turn.lerp(&other.turn, t),
            scale: self.scale.lerp(&other.scale, t),
            light: self.light.lerp(&other.light, t),
        }
    }
}

impl From<Deck> for Widget {
    fn from(value: Deck) -> Self {
        Self::with_mounted_value(
            || Local {
                held: Signal::new(None),
                went: Signal::new(None),
            },
            move |local, _| {
                let pile = value.gestures(local, value.build(local));
                let (deck, keys) = (value.clone(), local.clone());
                let pile = Focus::new(pile).on_key_event(move |_, event| {
                    let throw = match event.code {
                        Code::ArrowLeft => Throw::Left,
                        Code::ArrowRight => Throw::Right,
                        _ => return KeyEventResult::Ignored,
                    };
                    if event.state.is_down() {
                        deck.throw(&keys, throw);
                    }
                    KeyEventResult::Handled
                });
                let (count, top) = (value.cards.len(), value.top.get());
                let left = count.saturating_sub(top);
                Semantics::new(pile)
                    .role(SemanticRole::Group)
                    .label(value.label.clone())
                    .value(format!("{left} left"))
                    .container(true)
                    .explicit_child_nodes(true)
                    .into()
            },
        )
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
