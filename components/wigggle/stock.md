# Stock

What a share costs, and its course.

```sh
cargo incular add wigggle/stock
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/hues, wigggle/spark, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::stock::Stock;
use incular::prelude::*;

pub fn preview() -> Widget {
    let course = [96.2, 97.8, 97.1, 99.4, 98.9, 101.3, 102.6, 101.9, 104.4];
    Stock::new("KITE", "Kite & Sons", course).into()
}
```

## Examples

### Going down

```rust
use crate::ui::wigggle::stock::Stock;
use incular::prelude::*;

pub fn falling() -> Widget {
    let course = [58.4, 58.9, 57.2, 56.8, 57.5, 55.1, 54.6, 55.0, 53.7];
    Stock::new("ANVL", "Anvil Works", course).into()
}
```

## ui/wigggle/stock.rs

```rust
//! What a share costs, and its course.

use super::super::theme::Theme;
use super::{
    hues::{percent, trend},
    spark::spark,
    tile::{Shape, digits, header, line, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// The change is from the first of the `course` to the last.
#[derive(Clone, Debug, PartialEq)]
pub struct Stock {
    symbol: String,
    company: String,
    course: Vec<f32>,
}

impl Stock {
    #[must_use]
    pub fn new(
        symbol: impl Into<String>,
        company: impl Into<String>,
        course: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            company: company.into(),
            course: course.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    #[must_use]
    pub fn company(&self) -> &str {
        &self.company
    }

    /// The last value, or 0 without any.
    #[must_use]
    pub fn price(&self) -> f64 {
        self.course.last().copied().unwrap_or_default().into()
    }

    /// How much it went up, in percent.
    #[must_use]
    pub fn change(&self) -> f64 {
        let first = f64::from(self.course.first().copied().unwrap_or_default());
        if first == 0.0 {
            0.0
        } else {
            (self.price() - first) / first * 100.0
        }
    }

    /// The course as a line, in the colour of the change.
    #[must_use]
    pub fn line(&self, theme: &Theme) -> Widget {
        spark(&self.course, trend(theme, self.change()), None)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let change = percent(self.change());
        let color = trend(theme, self.change());
        let price = format!("{:.2}", self.price());
        let content = Column::new([
            header(theme, &self.symbol, None),
            Row::new([line(&self.company, Theme::small(theme.muted_foreground))]).into(),
            Expanded::new(Padding::new(
                EdgeInsets::symmetric(0.0, 6.0),
                self.line(theme),
            ))
            .into(),
            Text::new(price.clone())
                .style(digits(theme.card_foreground, 24.0))
                .into(),
            Text::new(change.clone()).style(Theme::small(color)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Square, content)))
            .role(SemanticRole::Image)
            .label(format!("{}, {}", self.symbol, self.company))
            .value(format!("{price}, {change}"))
            .into()
    }
}

impl From<Stock> for Widget {
    fn from(value: Stock) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
