# Month

This month, with today marked or with how busy each day was.

```sh
cargo incular add wigggle/month
```

- Works with incular 0.1.6
- Also adds: date, theme, wigggle/tile

## Usage

```rust
use crate::ui::{now::now, wigggle::month::Month};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| Month::new(now.date()).into())
}
```

## Examples

### Counts

How much there is on each day.

```rust
use crate::ui::{now::now, wigggle::month::Month};
use incular::prelude::*;

pub fn counts() -> Widget {
    now(|now| {
        Month::new(now.date())
            .counts((0..31).map(|day| day * 13 % 5))
            .into()
    })
}
```

### Start of the week

```rust
use crate::ui::{date::Weekday, now::now, wigggle::month::Month};
use incular::prelude::*;

pub fn week_start() -> Widget {
    now(|now| Month::new(now.date()).week_start(Weekday::Sunday).into())
}
```

## ui/wigggle/month.rs

```rust
//! This month, with today marked or with how busy each day was.

use super::{
    super::{
        date::{Date, Weekday},
        theme::{Theme, mix},
    },
    tile::{Shape, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Month {
    today: Date,
    week_start: Weekday,
    counts: Option<Rc<[u32]>>,
}

impl Month {
    #[must_use]
    pub const fn new(today: Date) -> Self {
        Self {
            today,
            week_start: Weekday::Sunday,
            counts: None,
        }
    }

    /// The day in the first column. Defaults to Sunday.
    #[must_use]
    pub const fn week_start(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// Shows squares in place of numbers, darker the more there was to do.
    /// `counts` has one number for each day from the first.
    #[must_use]
    pub fn counts(mut self, counts: impl IntoIterator<Item = u32>) -> Self {
        self.counts = Some(counts.into_iter().collect());
        self
    }

    fn cell(&self, theme: &Theme, day: u8) -> Widget {
        const CELL: f32 = 16.0;
        let today = day == self.today.day();
        let count = self
            .counts
            .as_ref()
            .map(|counts| counts.get(usize::from(day) - 1).copied().unwrap_or(0));
        let (fill, text) = match count {
            Some(count) => {
                let level = u8::try_from(count.min(4)).unwrap_or(4) * 20 + 8;
                (mix(theme.card, theme.card_foreground, level), None)
            }
            None if today => (theme.primary, Some(theme.primary_foreground)),
            None => (Color::TRANSPARENT, Some(theme.muted_foreground)),
        };
        let mut decoration = BoxDecoration::new()
            .color(fill)
            .border_radius(BorderRadius::circular(4.0));
        if today && count.is_some() {
            decoration = decoration.border(Border::new(1.5, theme.ring));
        }
        let size = if count.is_some() { CELL - 3.0 } else { CELL };
        let content: Widget = text.map_or_else(
            || SizedBox::shrink().into(),
            |color| tiny(&day.to_string(), color),
        );
        Container::new()
            .width(size)
            .height(size)
            .alignment(Alignment::CENTER)
            .decoration(decoration)
            .child(content)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let first = self.today.first_of_month();
        let before = usize::from(first.weekday().days_since(self.week_start));
        let days = self.today.last_of_month().day();
        let names = (0..7).map(|offset| {
            let day = Weekday::ALL
                .into_iter()
                .find(|day| day.days_since(self.week_start) == offset);
            let letter = day.map_or("", |day| &day.name()[..1]);
            tiny(letter, theme.card_foreground)
        });
        let blank = || SizedBox::shrink().into();
        let mut cells: Vec<Widget> = names.collect();
        cells.extend(std::iter::repeat_with(blank).take(before));
        cells.extend((1..=days).map(|day| self.cell(theme, day)));
        cells.resize_with(cells.len().next_multiple_of(7), blank);
        let weeks = cells.chunks(7).map(|week| {
            Row::new(
                week.iter()
                    .map(|cell| Expanded::new(Center::new(cell.clone()).height_factor(1.0))),
            )
        });
        let title = format!("{} {}", self.today.month_name(), self.today.year());
        let title = Text::new(title).style(Theme::label(theme.card_foreground));
        let content = Column::new([
            Widget::from(title),
            Expanded::new(Column::new(weeks).main_axis_alignment(MainAxisAlignment::SpaceBetween))
                .into(),
        ])
        .spacing(4.0);
        let spoken = self.counts.as_ref().map_or_else(
            || format!("Today is {}", self.today.long()),
            |counts| {
                let used = counts.iter().take(days.into());
                format!("{} in total", used.copied().map(u64::from).sum::<u64>())
            },
        );
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Square, content)))
            .role(SemanticRole::Image)
            .label(format!("{} {}", self.today.month_name(), self.today.year()))
            .value(spoken)
            .into()
    }
}

fn tiny(text: &str, color: Color) -> Widget {
    Text::new(text)
        .style(
            Theme::small(color)
                .font_size(10.0)
                .line_height_multiplier(1.3),
        )
        .into()
}

impl From<Month> for Widget {
    fn from(value: Month) -> Self {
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
