# Relative time

What time it is in several places.

```sh
cargo incular add kibo/relative_time
```

- Works with incular 0.1.6
- Also adds: letters, now, theme

## Usage

```rust
use crate::ui::kibo::relative_time::{RelativeTime, Zone};
use incular::prelude::*;

const HOUR: i32 = 3600;

fn zones() -> [Zone; 4] {
    [
        Zone::new("San Francisco", -8 * HOUR),
        Zone::new("London", 0),
        Zone::new("Mumbai", 5 * HOUR + HOUR / 2),
        Zone::new("Tokyo", 9 * HOUR),
    ]
}

pub fn preview() -> Widget {
    SizedBox::new()
        .width(320.0)
        .child(RelativeTime::new(zones()))
        .into()
}
```

## Examples

### One moment

When something happened or will happen, for everyone.

```rust
use crate::ui::kibo::relative_time::{RelativeTime, Zone};
use incular::prelude::*;

const HOUR: i32 = 3600;

fn zones() -> [Zone; 4] {
    [
        Zone::new("San Francisco", -8 * HOUR),
        Zone::new("London", 0),
        Zone::new("Mumbai", 5 * HOUR + HOUR / 2),
        Zone::new("Tokyo", 9 * HOUR),
    ]
}

pub fn moment() -> Widget {
    let launch = 1_783_602_000;
    SizedBox::new()
        .width(320.0)
        .child(RelativeTime::new(zones()).at(launch))
        .into()
}
```

## ui/kibo/relative_time.rs

```rust
//! What time it is in several places.

use super::super::{
    letters,
    now::{Now, now},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// A place and how far its clocks are from UTC.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Zone {
    name: String,
    offset: i32,
}

impl Zone {
    /// `offset` is in seconds, positive to the east.
    #[must_use]
    pub fn new(name: impl Into<String>, offset: i32) -> Self {
        Self {
            name: name.into(),
            offset,
        }
    }
}

/// The time now, or of one moment, for people in different places. It goes
/// on by itself.
#[derive(Clone)]
pub struct RelativeTime {
    zones: Vec<Zone>,
    at: Option<i64>,
}

impl RelativeTime {
    #[must_use]
    pub fn new(zones: impl IntoIterator<Item = Zone>) -> Self {
        Self {
            zones: zones.into_iter().collect(),
            at: None,
        }
    }

    /// Shows one moment, in seconds since 1970, such as when a meeting is.
    #[must_use]
    pub fn at(mut self, unix: i64) -> Self {
        self.at = Some(unix);
        self
    }

    fn row(zone: &Zone, unix: i64, theme: &Theme) -> Widget {
        let local = Now::new(unix, zone.offset);
        let second = local.local().rem_euclid(86_400);
        let time = format!(
            "{:02}:{:02}:{:02}",
            second / 3600,
            second / 60 % 60,
            second % 60
        );
        let date = local.date();
        let date = format!("{} {}", date.day(), date.month_name());
        let name =
            Container::new()
                .padding(EdgeInsets::symmetric(6.0, 2.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.secondary)
                        .border_radius(BorderRadius::circular(theme.radius - 4.0)),
                )
                .child(Text::new(zone.name.clone()).style(
                    Theme::small(theme.secondary_foreground).font_weight(FontWeight::MEDIUM),
                ));
        let quiet = Theme::small(theme.muted_foreground);
        let time_style = Theme::mono(Theme::small(theme.foreground));
        let spoken = format!("{}, {date}, {time}", zone.name);
        let row = Row::new([
            name.into(),
            Expanded::new(Text::new(date).style(quiet)).into(),
            Widget::from(Text::new(time).style(time_style)),
        ]);
        letters::spoken(spoken, row.spacing(8.0))
    }
}

impl From<RelativeTime> for Widget {
    fn from(value: RelativeTime) -> Self {
        let zones = value.zones;
        let build = move |unix: i64, context: &BuildContext<'_>| -> Self {
            let theme = Theme::of(context);
            let rows = zones
                .iter()
                .map(|zone| RelativeTime::row(zone, unix, &theme));
            Column::new(rows.collect::<Vec<Self>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(8.0)
                .into()
        };
        let (build, at) = (Rc::new(build), value.at);
        now(move |now| {
            let (build, unix) = (build.clone(), at.unwrap_or_else(|| now.unix()));
            Builder::new(move |context| build(unix, context)).into()
        })
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
