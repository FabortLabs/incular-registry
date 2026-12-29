# Digital clock

The time in large digits.

```sh
cargo incular add wigggle/digital_clock
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/tile, wigggle/time

## Usage

```rust
use crate::ui::{now::now, wigggle::{digital_clock::DigitalClock, time::Time}};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| {
        let time = Time::from_seconds(now.local());
        DigitalClock::new(now.date().long(), time).into()
    })
}
```

## Examples

### Twelve hours

```rust
use crate::ui::{now::now, wigggle::{digital_clock::DigitalClock, time::Time}};
use incular::prelude::*;

pub fn half_days() -> Widget {
    now(|now| {
        let time = Time::from_seconds(now.local());
        DigitalClock::new(now.date().long(), time)
            .half_days()
            .into()
    })
}
```

## ui/wigggle/digital_clock.rs

```rust
//! The time in large digits.

use super::{
    super::theme::Theme,
    tile::{Shape, digits, line, tile},
    time::Time,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// Rebuild it every minute with the new time.
#[derive(Clone, Debug)]
pub struct DigitalClock {
    label: String,
    time: Time,
    half_days: bool,
}

impl DigitalClock {
    /// `label` is shown below, such as a city or the date.
    #[must_use]
    pub fn new(label: impl Into<String>, time: Time) -> Self {
        Self {
            label: label.into(),
            time,
            half_days: false,
        }
    }

    /// Counts hours to 12, with AM and PM.
    #[must_use]
    pub const fn half_days(mut self) -> Self {
        self.half_days = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (time, half) = if self.half_days {
            let (time, half) = self.time.hours_12();
            (time, Some(half))
        } else {
            (self.time.hours_24(), None)
        };
        let spoken = half.map_or_else(|| time.clone(), |half| format!("{time} {half}"));
        // Narrower when the digits are wide ones.
        let time = line(&time, digits(theme.card_foreground, 48.0));
        let mut lines: Vec<Widget> = vec![FittedBox::new(time).fit(BoxFit::ScaleDown).into()];
        lines.extend(half.map(|half| line(half, Theme::label(theme.muted_foreground))));
        lines.push(line(&self.label, Theme::text(theme.muted_foreground)));
        let content = Column::new(lines)
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Square, content)))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken)
            .into()
    }
}

impl From<DigitalClock> for Widget {
    fn from(value: DigitalClock) -> Self {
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
