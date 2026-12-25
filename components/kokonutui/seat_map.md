# Seat map

The seats of a cabin or a hall, to choose some from.

```sh
cargo incular add kokonutui/seat_map
```

- Works with incular 0.1.6
- Also adds: button, kokonutui/amount_pad, pressable, theme

## Usage

```rust
use crate::ui::{
    kokonutui::seat_map::{SeatMap, Tier},
    theme::hex,
};
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(BTreeSet::from(["3C".to_owned()])),
        |selected, _| {
            let tiers = [
                Tier::new("More room", 2, 4800, hex(0x008b_5cf6)),
                Tier::new("Standard", 5, 1900, hex(0x0038_bdf8)),
            ];
            SeatMap::new("Seats", selected.clone(), [3, 3], tiers)
                .taken(["1A", "1F", "2C", "3A", "4D", "4E", "5B", "6F", "7A"])
                .into()
        },
    )
}
```

## ui/kokonutui/seat_map.rs

```rust
//! The seats of a cabin or a hall, to choose some from.

use super::{
    super::{button::Button, pressable::Pressable, theme::Theme},
    amount_pad::written,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{collections::BTreeSet, rc::Rc};

/// Rows that cost the same.
#[derive(Clone, Debug)]
pub struct Tier {
    name: String,
    rows: u16,
    price: u64,
    color: Color,
}

impl Tier {
    /// `price` is in the smallest unit, such as cents.
    #[must_use]
    pub fn new(name: impl Into<String>, rows: u16, price: u64, color: Color) -> Self {
        Self {
            name: name.into(),
            rows,
            price,
            color,
        }
    }
}

type OnContinue = Rc<dyn Fn(&BTreeSet<String>, u64)>;

/// Seats are named by row and letter, such as "12C".
#[derive(Clone)]
pub struct SeatMap {
    label: String,
    selected: Signal<BTreeSet<String>>,
    tiers: Rc<[Tier]>,
    blocks: Rc<[usize]>,
    taken: Rc<BTreeSet<String>>,
    most: usize,
    currency: String,
    on_continue: OnContinue,
}

const SEAT: f32 = 34.0;

impl SeatMap {
    /// `blocks` are how many seats are side by side, from aisle to aisle.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<BTreeSet<String>>,
        blocks: impl IntoIterator<Item = usize>,
        tiers: impl IntoIterator<Item = Tier>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            tiers: tiers.into_iter().collect(),
            blocks: blocks.into_iter().collect(),
            taken: Rc::new(BTreeSet::new()),
            most: 4,
            currency: "$".into(),
            on_continue: Rc::new(|_, _| {}),
        }
    }

    /// The seats that are gone.
    #[must_use]
    pub fn taken(mut self, seats: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.taken = Rc::new(seats.into_iter().map(Into::into).collect());
        self
    }

    /// How many can be chosen. Defaults to 4.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Goes before prices. Defaults to "$".
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Called with the seats and what they cost together.
    #[must_use]
    pub fn on_continue(mut self, on_continue: impl Fn(&BTreeSet<String>, u64) + 'static) -> Self {
        self.on_continue = Rc::new(on_continue);
        self
    }

    /// The kind of seat in `row`, counted from 1.
    fn tier(&self, row: u16) -> Option<&Tier> {
        let mut last = 0;
        self.tiers.iter().find(|tier| {
            last += tier.rows;
            row <= last
        })
    }

    /// What `seats` cost together.
    fn total(&self, seats: &BTreeSet<String>) -> u64 {
        let price = |seat: &String| {
            let row = seat.trim_end_matches(char::is_alphabetic).parse().ok()?;
            Some(self.tier(row)?.price)
        };
        seats.iter().filter_map(price).sum()
    }

    fn seat(&self, row: u16, letter: char, tier: &Tier, chosen: &BTreeSet<String>) -> Widget {
        let name = format!("{row}{letter}");
        let on = chosen.contains(&name);
        let taken = self.taken.contains(&name);
        let full = chosen.len() >= self.most && !on;
        let color = tier.color;
        let (seats, seat) = (self.selected.clone(), name.clone());
        let price = format!("{}, {}{}", tier.name, self.currency, written(tier.price));
        Pressable::new(name, move |theme, state| {
            let (fill, edge, text) = if taken {
                (theme.muted, theme.muted, theme.muted_foreground)
            } else if on {
                (theme.primary, theme.primary, theme.primary_foreground)
            } else if state.hovered {
                (theme.accent, color, theme.accent_foreground)
            } else {
                (theme.background, color, theme.foreground)
            };
            let sign = if taken {
                "×".to_owned()
            } else {
                letter.to_string()
            };
            Container::new()
                .width(SEAT)
                .height(SEAT)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.5, edge))
                        .border_radius(BorderRadius::circular(8.0)),
                )
                .child(Text::new(sign).style(Theme::small(text)))
                .into()
        })
        .radius(8.0)
        .enabled(!taken && !full)
        .semantics(move |semantics| {
            let said = if taken { "Taken" } else { price.as_str() };
            semantics.toggled(on).description(said)
        })
        .on_press(move || {
            seats.update(|seats| {
                if !seats.remove(&seat) {
                    seats.insert(seat.clone());
                }
            });
        })
        .into()
    }

    fn row(&self, row: u16, tier: &Tier, chosen: &BTreeSet<String>, theme: &Theme) -> Widget {
        let mut letters = 'A'..='Z';
        let mut parts: Vec<Widget> = Vec::new();
        for (index, block) in self.blocks.iter().enumerate() {
            if index > 0 {
                let number = Text::new(row.to_string()).style(Theme::small(theme.muted_foreground));
                let aisle = SizedBox::new().width(28.0).child(Center::new(number));
                parts.push(ExcludeSemantics::new(aisle).into());
            }
            let block = letters.by_ref().take(*block);
            parts.extend(block.map(|letter| self.seat(row, letter, tier, chosen)));
        }
        Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    }

    fn cabin(&self, chosen: &BTreeSet<String>, theme: &Theme) -> Widget {
        let mut row = 0;
        let mut parts: Vec<Widget> = Vec::new();
        for tier in self.tiers.iter() {
            let dot = Container::new().width(10.0).height(10.0).decoration(
                BoxDecoration::new()
                    .color(tier.color)
                    .border_radius(BorderRadius::circular(3.0)),
            );
            let price = format!("{} · {}{}", tier.name, self.currency, written(tier.price));
            let price = Text::new(price).style(Theme::small(theme.muted_foreground));
            let head = Row::new([Widget::from(dot), price.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            parts.push(Padding::new(EdgeInsets::only(0.0, 6.0, 0.0, 0.0), head).into());
            for _ in 0..tier.rows {
                row += 1;
                parts.push(self.row(row, tier, chosen, theme));
            }
        }
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let chosen = self.selected.get();
        let total = self.total(&chosen);
        let names: Vec<&str> = chosen.iter().map(String::as_str).collect();
        let names = if names.is_empty() {
            format!("Choose up to {} seats", self.most)
        } else {
            names.join(", ")
        };
        let price = format!("{}{}", self.currency, written(total));
        let words = Column::new([
            Text::new(names).style(Theme::label(theme.foreground)),
            Text::new(price).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let words = Semantics::new(words).live_region(true);
        let (go, seats) = (self.on_continue.clone(), chosen.clone());
        let next = Button::new("Continue")
            .enabled(!chosen.is_empty())
            .on_press(move || go(&seats, total));
        let foot = Row::new([Widget::from(Expanded::new(words)), next.into()]).spacing(12.0);
        let foot = SizedBox::new().width(300.0).child(foot);
        let all = Column::new([self.cabin(&chosen, theme), foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<SeatMap> for Widget {
    fn from(value: SeatMap) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
