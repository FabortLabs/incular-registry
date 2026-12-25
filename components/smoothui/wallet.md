# Wallet

Cards that look out of a wallet, and come up when they are chosen.

```sh
cargo incular add smoothui/wallet
```

- Works with incular 0.1.6
- Also adds: code_block, drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::wallet::{Wallet, WalletCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(1)),
        |chosen, _| {
            Wallet::new(
                [
                    WalletCard::new(
                        "Savings",
                        "0917",
                        "€ 12,480.00",
                        Color::rgba(15, 118, 110, 255),
                    ),
                    WalletCard::new(
                        "Everyday",
                        "4402",
                        "€ 1,264.35",
                        Color::rgba(79, 70, 229, 255),
                    ),
                    WalletCard::new("Travel", "7781", "$ 310.20", Color::rgba(251, 146, 60, 255)),
                ],
                chosen.clone(),
            )
            .into()
        },
    )
}
```

## ui/smoothui/wallet.rs

```rust
//! Cards that look out of a wallet, and come up when they are chosen.

use super::super::{
    code_block::code_style,
    drawing::{dashes, fade, filling, readable, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    config::Clip,
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletCard {
    pub name: String,
    /// The last digits, which tell cards apart.
    pub ending: String,
    pub balance: String,
    pub color: Color,
}

impl WalletCard {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        ending: impl Into<String>,
        balance: impl Into<String>,
        color: Color,
    ) -> Self {
        Self {
            name: name.into(),
            ending: ending.into(),
            balance: balance.into(),
            color,
        }
    }
}

/// Press a card to take it out, and once more to put it back.
#[derive(Clone)]
pub struct Wallet {
    cards: Rc<[WalletCard]>,
    chosen: Signal<Option<usize>>,
}

const WIDTH: f32 = 280.0;
const CARD: f32 = 150.0;
/// How much of a card looks out above the next one.
const OUT: f32 = 34.0;
/// How far a chosen card comes up.
const UP: f32 = 58.0;
const POCKET: f32 = 118.0;

impl Wallet {
    #[must_use]
    pub fn new(cards: impl IntoIterator<Item = WalletCard>, chosen: Signal<Option<usize>>) -> Self {
        Self {
            cards: cards.into_iter().collect(),
            chosen,
        }
    }

    fn card(&self, index: usize) -> Widget {
        let card = &self.cards[index];
        let (on, color) = (self.chosen.get() == Some(index), card.color);
        let ink = readable(color);
        let line = |text: &str, style| Text::new(text.to_owned()).style(style).max_lines(Some(1));
        let name = Expanded::new(line(&card.name, Theme::label(ink)));
        let ending = line(&format!("•• {}", card.ending), code_style(fade(ink, 0.85)));
        let top = Row::new([Widget::from(name), ending.into()]);
        let face = Column::new([
            Widget::from(SizedBox::new().height(20.0).child(top)),
            line(&card.balance, Theme::title(ink)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0);
        let face = ClipRect::new(
            Container::new()
                .width(WIDTH - 32.0)
                .height(CARD)
                .padding(EdgeInsets::symmetric(16.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border(Border::new(1.0, fade(ink, 0.18)))
                        .border_radius(BorderRadius::circular(12.0)),
                )
                .child(face),
        );
        let face = Widget::from(face);
        let label = format!("{}, ending in {}", card.name, card.ending);
        let (choose, balance) = (self.chosen.clone(), card.balance.clone());
        let card = Pressable::new(label, move |_, _| {
            ExcludeSemantics::new(face.clone()).into()
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.toggled(on).value(balance.clone()))
        .on_press(move || {
            choose.set((!on).then_some(index));
        });
        let rest = position(index).mul_add(OUT, UP);
        // Those behind it come up too, so that they still look out.
        let up = self.chosen.get().is_some_and(|chosen| index <= chosen);
        let top = if up { rest - UP } else { rest };
        let card = glide(top, top, Duration::from_millis(350), move |top| {
            Padding::new(EdgeInsets::only(0.0, top, 0.0, 0.0), card.clone()).into()
        });
        let card = Positioned::new(card).left(16.0).top(0.0);
        KeyedSubtree::new(ValueKey::new(index), card).into()
    }

    fn build(&self) -> Widget {
        let pocket = position(self.cards.len()).mul_add(OUT, UP);
        let leather = filling(Leather(hex(0x0044_2a1c)), draw_leather);
        let leather = Positioned::new(ExcludeSemantics::new(leather))
            .left(0.0)
            .top(pocket)
            .width(WIDTH)
            .height(POCKET);
        let cards = (0..self.cards.len()).map(|index| self.card(index));
        let all =
            Stack::new(cards.chain(std::iter::once(leather.into()))).clip_behavior(Clip::HardEdge);
        let all = SizedBox::new()
            .width(WIDTH)
            .height(pocket + POCKET)
            .child(all);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label("Wallet")
            .explicit_child_nodes(true)
            .into()
    }
}

#[derive(PartialEq)]
struct Leather(Color);

fn draw_leather(leather: &Leather, canvas: &mut Canvas, size: Size) {
    let shape = |inset: f32| {
        let at = Offset::new(inset, inset);
        let size = Size::new(
            inset.mul_add(-2.0, size.width),
            inset.mul_add(-2.0, size.height),
        );
        RRect::new(
            Rect::from_origin_size(at, size),
            CornerRadii::uniform(18.0 - inset),
        )
    };
    canvas.draw_rrect(shape(0.0), &Paint::new().color(leather.0));
    canvas.draw_rrect(shape(0.5), &stroke(fade(Color::WHITE, 0.14), 1.0));
    let seam = stroke(fade(hex(0x00fd_ba74), 0.6), 1.4);
    let corners = [
        Offset::new(16.0, 9.0),
        Offset::new(size.width - 16.0, 9.0),
        Offset::new(size.width - 9.0, 16.0),
        Offset::new(size.width - 9.0, size.height - 16.0),
        Offset::new(size.width - 16.0, size.height - 9.0),
        Offset::new(16.0, size.height - 9.0),
        Offset::new(9.0, size.height - 16.0),
        Offset::new(9.0, 16.0),
        Offset::new(16.0, 9.0),
    ];
    for [from, to] in dashes(&corners, 6.0, 4.0) {
        canvas.draw_line(from, to, &seam);
    }
}

impl From<Wallet> for Widget {
    fn from(value: Wallet) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
