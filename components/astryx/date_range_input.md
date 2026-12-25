# Date range input

A field that opens a calendar to pick a first and a last day.

```sh
cargo incular add astryx/date_range_input
```

- Works with incular 0.1.6
- Also adds: button, calendar, date, field_popover

## Usage

```rust
use crate::ui::{
    astryx::date_range_input::DateRangeInput, calendar::DateRange, date::Date,
};
use incular::prelude::*;

fn sample(range: Option<DateRange>, today: Date) -> DateRangeInput {
    DateRangeInput::new("Dates of the stay", Signal::new(range), today)
}

pub fn preview() -> Widget {
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let back = |days: i32| DateRange {
        start: today.add_days(-days),
        end: Some(today),
    };
    let input = sample(Some(back(6)), today).shortcuts([
        ("Last 7 days", back(6)),
        ("Last 30 days", back(29)),
        ("This month", back(19)),
    ]);
    SizedBox::new().width(320.0).child(input).into()
}
```

## Examples

### Empty

```rust
use crate::ui::{
    astryx::date_range_input::DateRangeInput, calendar::DateRange, date::Date,
};
use incular::prelude::*;

fn sample(range: Option<DateRange>, today: Date) -> DateRangeInput {
    DateRangeInput::new("Dates of the stay", Signal::new(range), today)
}

pub fn empty() -> Widget {
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let input = sample(None, today);
    SizedBox::new().width(320.0).child(input).into()
}
```

## ui/astryx/date_range_input.rs

```rust
//! A field that opens a calendar to pick a first and a last day.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    calendar::{Calendar, DateRange},
    date::Date,
    field_popover::FieldPopover,
};
use incular::prelude::*;
use std::rc::Rc;

/// The days are a signal you own. `None` shows the placeholder.
#[derive(Clone)]
pub struct DateRangeInput {
    label: String,
    range: Signal<Option<DateRange>>,
    today: Date,
    shortcuts: Rc<[(String, DateRange)]>,
}

impl DateRangeInput {
    /// `label` is the accessible name; it is not drawn. `today` is marked in
    /// the calendar.
    #[must_use]
    pub fn new(label: impl Into<String>, range: Signal<Option<DateRange>>, today: Date) -> Self {
        Self {
            label: label.into(),
            range,
            today,
            shortcuts: Rc::new([]),
        }
    }

    /// Ranges with a name, such as `Last 7 days`, in a row over the calendar.
    #[must_use]
    pub fn shortcuts<N: Into<String>>(
        mut self,
        shortcuts: impl IntoIterator<Item = (N, DateRange)>,
    ) -> Self {
        let shortcuts = shortcuts.into_iter();
        self.shortcuts = shortcuts
            .map(|(name, range)| (name.into(), range))
            .collect();
        self
    }

    fn build(&self) -> Widget {
        let shown = self.range.get().map(|DateRange { start, end }| {
            let end = end.map_or_else(|| "…".to_string(), Date::long);
            format!("{} – {end}", start.long())
        });
        let own = self.clone();
        FieldPopover::new(self.label.clone(), shown, move |_, panel| {
            let (range, close) = (own.range.clone(), panel.clone());
            let calendar = Calendar::range(own.range.clone(), own.today)
                .autofocus(true)
                .on_pick(move |_| {
                    // The second pick completes it.
                    if range
                        .get_untracked()
                        .is_some_and(|range| range.end.is_some())
                    {
                        close.close();
                    }
                });
            if own.shortcuts.is_empty() {
                return calendar.into();
            }
            let shortcuts = own.shortcuts.iter().map(|(name, days)| {
                let (range, close, days) = (own.range.clone(), panel.clone(), *days);
                Button::new(name.clone())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small)
                    .on_press(move || {
                        range.set(Some(days));
                        close.close();
                    })
            });
            let shortcuts = Wrap::new(shortcuts).spacing(6.0).run_spacing(6.0);
            let shortcuts = SizedBox::new().width(252.0).child(shortcuts);
            Column::new([Widget::from(shortcuts), calendar.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
        })
        .placeholder("Pick the first and last day")
        .into()
    }
}

impl From<DateRangeInput> for Widget {
    fn from(value: DateRangeInput) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
