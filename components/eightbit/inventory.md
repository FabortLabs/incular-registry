# Inventory

What a player carries, in a grid of slots.

```sh
cargo incular add eightbit/inventory
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, letters, pressable, theme

## Usage

```rust
use crate::ui::eightbit::{
    inventory::{Inventory, Item, Rarity},
    pixel::sprite,
};
use incular::prelude::*;

const SWORD: [&str; 8] = [
    "......00", ".....000", "....000.", "1..000..", ".1000...", "..10....", ".2.1....", "2...1...",
];

const FLASK: [&str; 8] = [
    "..1111..", "...00...", "...00...", "..0000..", ".022220.", "02222220", "02222220", ".000000.",
];

const COIN: [&str; 8] = [
    "..0000..", ".011110.", "01122110", "01121110", "01122110", "01111110", ".011110.", "..0000..",
];

const KEY: [&str; 8] = [
    ".000....", "0...0...", "0...0...", ".000....", "..0.....", "..00....", "..0.....", "..00....",
];

pub fn preview() -> Widget {
    let art = |rows: &'static [&'static str], colors: [Color; 3]| {
        sprite(rows, &colors, Size::new(32.0, 32.0))
    };
    let (steel, gold) = (
        Color::rgba(148, 163, 184, 255),
        Color::rgba(234, 179, 8, 255),
    );
    let (brown, red) = (Color::rgba(180, 83, 9, 255), Color::rgba(220, 38, 38, 255));
    let dark = Color::rgba(161, 98, 7, 255);
    Inventory::new(
        "Bag",
        5,
        15,
        [
            Item::new(
                "Moon blade",
                "Cuts what is not there.",
                art(&SWORD, [steel, gold, brown]),
            )
            .rarity(Rarity::Legendary),
            Item::new(
                "Red flask",
                "Gives back 40 health.",
                art(&FLASK, [steel, brown, red]),
            )
            .count(3)
            .rarity(Rarity::Rare),
            Item::new(
                "Coin",
                "Merchants like them.",
                art(&COIN, [dark, gold, dark]),
            )
            .count(96),
            Item::new(
                "Cellar key",
                "It smells of salt.",
                art(&KEY, [gold, gold, gold]),
            )
            .rarity(Rarity::Epic),
        ],
        Signal::new(Some(0)),
    )
    .into()
}
```

## ui/eightbit/inventory.rs

```rust
//! What a player carries, in a grid of slots.

use super::{
    super::{
        letters::position,
        pressable::Pressable,
        theme::{Theme, hex, mix},
    },
    pixel::{frame, words},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// How rare something is, which gives its slot a colour.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Rarity {
    #[default]
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    const fn name(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
        }
    }

    const fn color(self) -> Option<Color> {
        match self {
            Self::Common => None,
            Self::Rare => Some(hex(0x003b_82f6)),
            Self::Epic => Some(hex(0x00a8_55f7)),
            Self::Legendary => Some(hex(0x00f5_9e0b)),
        }
    }
}

#[derive(Clone)]
pub struct Item {
    name: String,
    about: String,
    picture: Widget,
    count: u16,
    rarity: Rarity,
}

impl Item {
    /// A 32 by 32 picture, such as a [`sprite`](super::pixel::sprite).
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        about: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            picture: picture.into(),
            count: 1,
            rarity: Rarity::default(),
        }
    }

    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    #[must_use]
    pub const fn rarity(mut self, rarity: Rarity) -> Self {
        self.rarity = rarity;
        self
    }
}

/// `chosen` is the slot whose item is described below, counted from 0.
#[derive(Clone)]
pub struct Inventory {
    title: String,
    slots: Rc<[Option<Item>]>,
    columns: usize,
    chosen: Signal<Option<usize>>,
}

const SLOT: f32 = 48.0;
const GAP: f32 = 4.0;

impl Inventory {
    /// `room` is how many slots there are. Those without an item are empty.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        columns: usize,
        room: usize,
        items: impl IntoIterator<Item = Item>,
        chosen: Signal<Option<usize>>,
    ) -> Self {
        let mut slots: Vec<Option<Item>> = items.into_iter().map(Some).collect();
        slots.resize_with(room.max(slots.len()), || None);
        Self {
            title: title.into(),
            slots: slots.into(),
            columns: columns.max(1),
            chosen,
        }
    }

    fn slot(&self, index: usize, theme: &Theme) -> Widget {
        const INNER: f32 = 40.0;
        let on = self.chosen.get() == Some(index);
        let Some(item) = self.slots[index].clone() else {
            let empty = SizedBox::new().width(INNER).height(INNER);
            return frame(empty, theme.muted, theme.border);
        };
        let label = if item.count > 1 {
            format!("{}, {} of them", item.name, item.count)
        } else {
            item.name.clone()
        };
        let chosen = self.chosen.clone();
        Pressable::new(label, move |theme, state| {
            let mut fill = item
                .rarity
                .color()
                .map_or(theme.card, |color| mix(theme.card, color, 30));
            if state.hovered {
                fill = mix(fill, theme.foreground, 12);
            }
            let mut layers = vec![Widget::from(Positioned::fill(Center::new(
                item.picture.clone(),
            )))];
            if item.count > 1 {
                let count = words(item.count.to_string(), theme.card_foreground, 11.0);
                let count = Container::new()
                    .color(theme.card)
                    .padding(EdgeInsets::symmetric(2.0, 0.0))
                    .child(count);
                layers.push(Positioned::new(count).right(0.0).bottom(0.0).into());
            }
            let slot = SizedBox::new()
                .width(INNER)
                .height(INNER)
                .child(Stack::new(layers));
            let line = if on { theme.ring } else { theme.foreground };
            frame(ExcludeSemantics::new(slot), fill, line)
        })
        .radius(0.0)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            chosen.set((!on).then_some(index));
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = words(self.title.clone(), theme.card_foreground, 16.0);
        let slots = (0..self.slots.len()).map(|index| self.slot(index, theme));
        let wide = position(self.columns).mul_add(SLOT + GAP, -GAP);
        let slots = Wrap::new(slots).spacing(GAP).run_spacing(GAP);
        let slots = SizedBox::new().width(wide + 0.1).child(slots);
        let chosen = self
            .chosen
            .get()
            .and_then(|index| self.slots.get(index)?.as_ref());
        let (name, about, color) = chosen.map_or_else(
            || (String::new(), String::new(), None),
            |item| {
                let name = format!("{} ({})", item.name, item.rarity.name());
                (name, item.about.clone(), item.rarity.color())
            },
        );
        let color = color.unwrap_or(theme.card_foreground);
        let about = Column::new([
            words(name, color, 13.0),
            words(about, theme.muted_foreground, 12.0),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let about = Semantics::new(about).live_region(true);
        let about = SizedBox::new().width(wide).height(58.0).child(about);
        let all = Column::new([Widget::from(title), slots.into(), about.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        let all = Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .explicit_child_nodes(true);
        frame(
            Padding::new(EdgeInsets::all(16.0), all),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<Inventory> for Widget {
    fn from(value: Inventory) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
