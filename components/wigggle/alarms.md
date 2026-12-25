# Alarms

Alarms to switch on and off.

```sh
cargo incular add wigggle/alarms
```

- Works with incular 0.1.6
- Also adds: switch, theme, wigggle/tile, wigggle/time

## Usage

```rust
use crate::ui::wigggle::{alarms::Alarms, time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let alarm = |hour: i64, minute: i64, on| {
        (
            Time::from_seconds((hour * 60 + minute) * 60),
            Signal::new(on),
        )
    };
    Alarms::new(
        "Alarms",
        [alarm(7, 0, true), alarm(12, 30, false), alarm(22, 0, true)],
    )
    .into()
}
```

## ui/wigggle/alarms.rs

```rust
//! Alarms to switch on and off.

use super::{
    super::{switch::Switch, theme::Theme},
    tile::{Shape, digits, header, tile},
    time::Time,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Three alarms fit. Whether each is on is a signal you own.
#[derive(Clone)]
pub struct Alarms {
    title: String,
    alarms: Rc<[(Time, Signal<bool>)]>,
}

impl Alarms {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        alarms: impl IntoIterator<Item = (Time, Signal<bool>)>,
    ) -> Self {
        Self {
            title: title.into(),
            alarms: alarms.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let on = self.alarms.iter().filter(|(_, on)| on.get()).count();
        let switches = self.alarms.iter().map(|(time, on)| {
            let time = time.hours_24();
            // The switch says the time itself.
            let text = Text::new(time.clone()).style(digits(theme.card_foreground, 16.0));
            Row::new([
                Widget::from(Expanded::new(ExcludeSemantics::new(text))),
                Switch::new(time, on.clone()).into(),
            ])
        });
        let list = Column::new(switches)
            .main_axis_alignment(MainAxisAlignment::SpaceEvenly)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let content = Column::new([
            header(theme, &self.title, Some(&format!("{on} on"))),
            Expanded::new(list).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Alarms> for Widget {
    fn from(value: Alarms) -> Self {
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
