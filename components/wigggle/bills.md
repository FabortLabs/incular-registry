# Bills

Bills to pay, which a click ticks off.

```sh
cargo incular add wigggle/bills
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::bills::{Bill, Bills};
use incular::prelude::*;

pub fn preview() -> Widget {
    Bills::new(
        "Bills this week",
        [
            Bill::new("Rent", "Paid on Monday", "€1,150"),
            Bill::new("Electricity", "Tomorrow", "€64"),
            Bill::new("Phone", "Friday 28", "€19"),
        ],
        Signal::new(vec![0]),
    )
    .into()
}
```

## ui/wigggle/bills.rs

```rust
//! Bills to pay, which a click ticks off.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    tile::{Shape, header, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bill {
    pub name: String,
    pub due: String,
    pub amount: String,
}

impl Bill {
    /// Both `due` and `amount` are shown as given.
    #[must_use]
    pub fn new(name: impl Into<String>, due: impl Into<String>, amount: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            due: due.into(),
            amount: amount.into(),
        }
    }
}

/// `paid` holds the numbers of those that are paid, in order. There is room
/// for three.
#[derive(Clone)]
pub struct Bills {
    title: String,
    bills: Rc<[Bill]>,
    paid: Signal<Vec<usize>>,
}

impl Bills {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        bills: impl IntoIterator<Item = Bill>,
        paid: Signal<Vec<usize>>,
    ) -> Self {
        Self {
            title: title.into(),
            bills: bills.into_iter().take(3).collect(),
            paid,
        }
    }

    fn row(&self, index: usize, done: bool) -> Widget {
        let (bill, paid) = (self.bills[index].clone(), self.paid.clone());
        let about = format!("{}, {}", bill.due, bill.amount);
        Pressable::new(bill.name.clone(), move |theme, _| {
            let (ink, fill) = if done {
                (theme.primary_foreground, theme.primary)
            } else {
                (Color::TRANSPARENT, Color::TRANSPARENT)
            };
            let line = if done { theme.primary } else { theme.input };
            let mark = Container::new()
                .width(20.0)
                .height(20.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.5, line))
                        .border_radius(BorderRadius::circular(10.0)),
                )
                .child(icon(Glyph::Check, 12.0, ink));
            let name = if done {
                Theme::label(theme.muted_foreground).decoration(TextDecoration::LINE_THROUGH)
            } else {
                Theme::label(theme.card_foreground)
            };
            let one = |text: &str, style: TextStyle| {
                Text::new(text.to_owned()).style(style).max_lines(Some(1))
            };
            let names = Column::new([
                one(&bill.name, name.clone()),
                one(&bill.due, Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
            Row::new([
                Widget::from(mark),
                Expanded::new(names).into(),
                one(&bill.amount, name).into(),
            ])
            .spacing(12.0)
            .into()
        })
        .semantics(move |semantics| {
            let semantics = semantics.role(SemanticRole::Checkbox).checked(done);
            semantics.description(about.clone())
        })
        .on_press(move || {
            paid.update(|paid| {
                if done {
                    paid.retain(|other| *other != index);
                } else {
                    paid.push(index);
                    paid.sort_unstable();
                }
            });
        })
        .into()
    }
}

impl From<Bills> for Widget {
    fn from(value: Bills) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let paid = value.paid.get();
            let left = value.bills.len().saturating_sub(paid.len());
            let note = if left == 0 {
                "all paid".to_owned()
            } else {
                format!("{left} left")
            };
            let rows = (0..value.bills.len()).map(|index| value.row(index, paid.contains(&index)));
            let rows: Vec<Self> = rows.collect();
            let all = std::iter::once(header(&theme, &value.title, Some(&note))).chain(rows);
            let all = Column::new(all)
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            Semantics::new(tile(&theme, Shape::Wide, all))
                .role(SemanticRole::Group)
                .label(value.title.clone())
                .explicit_child_nodes(true)
                .into()
        })
        .into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
