# Relative time card

How long ago something was, with the exact time when the pointer rests on it.

```sh
cargo incular add diceui/relative_time_card
```

- Works with incular 0.1.6
- Also adds: button, hover_card, kibo/relative_time, now

## Usage

```rust
use crate::ui::{
    diceui::relative_time_card::RelativeTimeCard, kibo::relative_time::Zone, now::Now,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        // Three hours before the example is first shown.
        || std::cell::Cell::new(None),
        |start, context| {
            let now = Now::of(context).unix();
            let at = start.get().unwrap_or(now - 3 * 3600);
            start.set(Some(at));
            let zones = [
                Zone::new("UTC", 0),
                Zone::new("New York", -4 * 3600),
                Zone::new("Tokyo", 9 * 3600),
            ];
            RelativeTimeCard::new(at, zones).into()
        },
    )
}
```

## ui/diceui/relative_time_card.rs

```rust
//! How long ago something was, with the exact time when the pointer rests on
//! it.

use super::super::{
    button::{Button, ButtonVariant},
    hover_card::HoverCard,
    kibo::relative_time::{RelativeTime, Zone},
    now::now,
};
use incular::prelude::*;

/// It counts on by itself.
#[derive(Clone)]
pub struct RelativeTimeCard {
    at: i64,
    zones: Vec<Zone>,
}

impl RelativeTimeCard {
    /// `at` is in seconds since 1970. The card has the time in each of
    /// `zones`.
    #[must_use]
    pub fn new(at: i64, zones: impl IntoIterator<Item = Zone>) -> Self {
        Self {
            at,
            zones: zones.into_iter().collect(),
        }
    }
}

/// How long before `now`, or after it, `at` is, both in seconds.
#[must_use]
pub fn ago(at: i64, now: i64) -> String {
    let units = [
        (31_536_000, "year"),
        (2_592_000, "month"),
        (604_800, "week"),
        (86_400, "day"),
        (3_600, "hour"),
        (60, "minute"),
    ];
    let apart = (now - at).abs();
    let Some((length, unit)) = units.into_iter().find(|(length, _)| apart >= *length) else {
        return "just now".into();
    };
    let count = apart / length;
    let many = if count == 1 { "" } else { "s" };
    if at < now {
        format!("{count} {unit}{many} ago")
    } else {
        format!("in {count} {unit}{many}")
    }
}

impl From<RelativeTimeCard> for Widget {
    fn from(value: RelativeTimeCard) -> Self {
        now(move |now| {
            let text = ago(value.at, now.unix());
            let (at, zones) = (value.at, value.zones.clone());
            let link = Button::new(text.clone()).variant(ButtonVariant::Link);
            HoverCard::new(text, link, move |_| {
                RelativeTime::new(zones.clone()).at(at).into()
            })
            .into()
        })
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
