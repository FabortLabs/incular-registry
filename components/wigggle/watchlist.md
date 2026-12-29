# Watchlist

Some shares under each other.

```sh
cargo incular add wigggle/watchlist
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/hues, wigggle/stock, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::{stock::Stock, watchlist::Watchlist};
use incular::prelude::*;

pub fn preview() -> Widget {
    Watchlist::new(
        "Watchlist",
        [
            Stock::new(
                "KITE",
                "Kite & Sons",
                [96.2, 97.8, 97.1, 99.4, 101.3, 101.9, 104.4],
            ),
            Stock::new(
                "ANVL",
                "Anvil Works",
                [58.4, 58.9, 57.2, 57.5, 55.1, 55.0, 53.7],
            ),
            Stock::new(
                "MOSS",
                "Moss Gardens",
                [12.1, 12.0, 12.3, 12.2, 12.6, 12.5, 12.8],
            ),
        ],
    )
    .into()
}
```

## ui/wigggle/watchlist.rs

```rust
//! Some shares under each other.

use super::{
    super::theme::Theme,
    hues::{percent, trend},
    stock::Stock,
    tile::{Shape, header, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// There is room for three.
#[derive(Clone, Debug)]
pub struct Watchlist {
    title: String,
    stocks: Vec<Stock>,
}

impl Watchlist {
    #[must_use]
    pub fn new(title: impl Into<String>, stocks: impl IntoIterator<Item = Stock>) -> Self {
        Self {
            title: title.into(),
            stocks: stocks.into_iter().take(3).collect(),
        }
    }

    fn row(stock: &Stock, theme: &Theme) -> Widget {
        let two = |top: String, low: String, color: Color, side: CrossAxisAlignment| {
            Column::new([
                Text::new(top)
                    .style(Theme::label(theme.card_foreground))
                    .max_lines(Some(1)),
                Text::new(low)
                    .style(Theme::small(color))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(side)
        };
        let names = two(
            stock.symbol().to_owned(),
            stock.company().to_owned(),
            theme.muted_foreground,
            CrossAxisAlignment::Start,
        );
        let (price, change) = (format!("{:.2}", stock.price()), percent(stock.change()));
        let said = format!("{}, {price}, {change}", stock.company());
        let numbers = two(
            price,
            change,
            trend(theme, stock.change()),
            CrossAxisAlignment::End,
        );
        let line = SizedBox::new()
            .width(72.0)
            .height(28.0)
            .child(stock.line(theme));
        let row = Row::new([
            Widget::from(Expanded::new(names)),
            line.into(),
            SizedBox::new()
                .width(76.0)
                .child(Align::new(Alignment::CENTER_RIGHT, numbers).height_factor(1.0))
                .into(),
        ])
        .spacing(12.0);
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::ListItem)
            .label(said)
            .into()
    }
}

impl From<Watchlist> for Widget {
    fn from(value: Watchlist) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let rows = value.stocks.iter();
            let rows = rows.map(|stock| Watchlist::row(stock, &theme));
            let all = std::iter::once(header(&theme, &value.title, None)).chain(rows);
            let all = Column::new(all)
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            Semantics::new(tile(&theme, Shape::Wide, all))
                .role(SemanticRole::List)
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
