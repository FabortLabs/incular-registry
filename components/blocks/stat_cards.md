# Stat cards

Figures in cards of the same height, in as many columns as there is room for.

```sh
cargo incular add blocks/stat_cards
```

- Works with incular 0.1.6
- Also adds: diceui/stat

## Usage

```rust
use crate::ui::{blocks::stat_cards::StatCards, diceui::stat::{Stat, Trend}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cards = StatCards::new([
        Stat::new("Revenue", "$12,480")
            .trend(Trend::Good, "↑ 12.5% since May")
            .description("More people stayed"),
        Stat::new("New customers", "1,234")
            .trend(Trend::Bad, "↓ 20% since May")
            .description("Fewer came from search"),
        Stat::new("Active accounts", "45,678")
            .trend(Trend::Good, "↑ 8.1% since May")
            .description("The most so far"),
        Stat::new("Growth", "4.5%")
            .trend(Trend::Neutral, "The same as in May")
            .description("As planned"),
    ]);
    Padding::new(EdgeInsets::all(24.0), cards).into()
}
```

## Examples

### Two cards

They share the width.

```rust
use crate::ui::{blocks::stat_cards::StatCards, diceui::stat::{Stat, Trend}};
use incular::prelude::*;

pub fn fewer() -> Widget {
    let cards = StatCards::new([
        Stat::new("Open tickets", "18").trend(Trend::Good, "↓ 6 since Monday"),
        Stat::new("Time to the first answer", "42 min").trend(Trend::Bad, "↑ 9 min since Monday"),
    ]);
    Padding::new(EdgeInsets::all(24.0), cards).into()
}
```

## ui/blocks/stat_cards.rs

```rust
//! Figures in cards of the same height, in as many columns as there is room
//! for.

use super::super::diceui::stat::Stat;
use incular::{prelude::*, widgets::IntrinsicHeight};

#[derive(Clone)]
pub struct StatCards {
    stats: Vec<Stat>,
    narrowest: f32,
}

impl StatCards {
    #[must_use]
    pub fn new(stats: impl IntoIterator<Item = Stat>) -> Self {
        Self {
            stats: stats.into_iter().collect(),
            narrowest: 200.0,
        }
    }

    /// How narrow a card may get before there are fewer in a row. Defaults to
    /// 200.
    #[must_use]
    pub fn narrowest(mut self, width: f32) -> Self {
        self.narrowest = width;
        self
    }
}

impl From<StatCards> for Widget {
    fn from(value: StatCards) -> Self {
        const GAP: f32 = 16.0;
        LayoutBuilder::new(move |_, constraints| {
            let fits = |columns: u16| {
                let columns = f32::from(columns);
                columns.mul_add(value.narrowest + GAP, -GAP) <= constraints.max_width()
            };
            // Halves, so that no card is alone in the last row of four.
            let columns = [4, 2].into_iter().find(|columns| fits(*columns));
            let columns = usize::from(columns.unwrap_or(1)).min(value.stats.len().max(1));
            let rows = value.stats.chunks(columns).map(|stats| {
                let mut cells: Vec<Self> = stats
                    .iter()
                    .map(|stat| Expanded::new(stat.clone()).into())
                    .collect();
                cells.resize_with(columns, || Expanded::new(SizedBox::shrink()).into());
                let row = Row::new(cells)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(GAP);
                IntrinsicHeight::new(row)
            });
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(GAP)
                .into()
        })
        .into()
    }
}

// Adapted from shadcn/ui, <https://github.com/shadcn-ui/ui>, under the MIT License:
//
// Copyright (c) 2023 shadcn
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
