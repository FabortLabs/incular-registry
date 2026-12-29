# Time input

A field for a time of day. It reads what people type, such as `9:30`, `930` or `9:30 pm`.

```sh
cargo incular add astryx/time_input
```

- Works with incular 0.1.6
- Also adds: input, wigggle/time

## Usage

```rust
use crate::ui::{astryx::time_input::TimeInput, wigggle::time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let start = Signal::new(Time::new(9, 30, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("Start", start))
        .into()
}
```

## Examples

### Twelve hours

With a.m. and p.m. The value stays the same.

```rust
use crate::ui::{astryx::time_input::TimeInput, wigggle::time::Time};
use incular::prelude::*;

pub fn twelve_hours() -> Widget {
    let end = Signal::new(Time::new(17, 0, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("End", end).twelve_hours())
        .into()
}
```

### Disabled

```rust
use crate::ui::{astryx::time_input::TimeInput, wigggle::time::Time};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let time = Signal::new(Time::new(12, 0, 0));
    SizedBox::new()
        .width(140.0)
        .child(TimeInput::new("Lunch", time).enabled(false))
        .into()
}
```

## ui/astryx/time_input.rs

```rust
//! A field for a time of day. It reads what people type, such as `9:30`,
//! `930` or `9:30 pm`.

use super::super::{input::Input, wigggle::time::Time};
use incular::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The time is a signal you own; it is `None` while the field is empty. The
/// arrow keys move it by the step.
#[derive(Clone)]
pub struct TimeInput {
    label: String,
    time: Signal<Option<Time>>,
    step: i64,
    twelve_hours: bool,
    between: Option<(Time, Time)>,
    enabled: bool,
}

/// The state one mounted field keeps between builds.
struct Local {
    text: RefCell<TextEditingController>,
    /// The time the text stands for.
    shown: Rc<Cell<Option<Time>>>,
    invalid: Signal<bool>,
}

/// The time that `text` says, on a clock of 24 hours or with `am` or `pm`.
#[must_use]
pub fn parse_time(text: &str) -> Option<Time> {
    let text = text.trim().to_lowercase().replace('.', "");
    let half = |suffix, afternoon| Some((text.strip_suffix(suffix)?, Some(afternoon)));
    let (digits, afternoon) = half("pm", true)
        .or_else(|| half("am", false))
        .unwrap_or((text.as_str(), None));
    let digits = digits.trim();
    let (hour, minute) = match digits.split_once(':') {
        Some(parts) => parts,
        // `930` is half past nine.
        None if digits.is_ascii() && digits.len() > 2 => digits.split_at(digits.len() - 2),
        None => (digits, "0"),
    };
    let number = |part: &str| -> Option<u8> {
        let plain = (1..=2).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit());
        if plain { part.parse().ok() } else { None }
    };
    let hour = match (number(hour)?, afternoon) {
        (hour, None) => hour,
        (hour @ 1..=12, Some(afternoon)) => hour % 12 + if afternoon { 12 } else { 0 },
        _ => return None,
    };
    Time::new(hour, number(minute)?, 0)
}

impl TimeInput {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, time: Signal<Option<Time>>) -> Self {
        Self {
            label: label.into(),
            time,
            step: 15,
            twelve_hours: false,
            between: None,
            enabled: true,
        }
    }

    /// How many minutes the arrow keys move the time. It is 15 at first.
    #[must_use]
    pub fn step(mut self, minutes: u16) -> Self {
        self.step = i64::from(minutes.max(1));
        self
    }

    /// Writes `2:05 PM` instead of `14:05`.
    #[must_use]
    pub const fn twelve_hours(mut self) -> Self {
        self.twelve_hours = true;
        self
    }

    /// The first and the last time that can be given.
    #[must_use]
    pub const fn between(mut self, first: Time, last: Time) -> Self {
        self.between = Some((first, last));
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn text(&self, time: Option<Time>) -> String {
        let Some(time) = time else {
            return String::new();
        };
        if self.twelve_hours {
            let (clock, half) = time.hours_12();
            format!("{clock} {half}")
        } else {
            time.hours_24()
        }
    }

    fn allows(&self, time: Time) -> bool {
        self.between
            .is_none_or(|(first, last)| (first..=last).contains(&time))
    }

    /// Takes the text while it is a time or empty.
    fn read(&self, local: &Local, text: &str) {
        let time = parse_time(text).filter(|time| self.allows(*time));
        let valid = time.is_some() || text.trim().is_empty();
        local.invalid.set(!valid);
        if valid {
            self.set(local, time);
        }
    }

    fn set(&self, local: &Local, time: Option<Time>) {
        local.shown.set(time);
        if self.time.get_untracked() != time {
            self.time.set(time);
        }
    }

    /// Writes the time the usual way. Text that is no time stays, to be put
    /// right.
    fn tidy(&self, local: &Local) {
        if !local.invalid.get_untracked() {
            local.write(self.text(self.time.get_untracked()));
        }
    }

    /// Moves to the next multiple of the step, within the day.
    fn go(&self, local: &Local, forward: bool) {
        let step = self.step * 60;
        let now = self.time.get_untracked().map_or(0, Time::seconds);
        let next = if forward {
            (now.div_euclid(step) + 1) * step
        } else {
            (now - 1).div_euclid(step) * step
        };
        let mut next = Time::from_seconds(next);
        if let Some((first, last)) = self.between.filter(|(first, last)| first <= last) {
            next = next.clamp(first, last);
        }
        self.set(local, Some(next));
        local.invalid.set(false);
        local.write(self.text(Some(next)));
    }

    fn build(&self, local: &Rc<Local>) -> Widget {
        let time = self.time.get();
        if local.shown.get() != time {
            // The app changed it. Text cannot change during a build, so the
            // field gets a new controller.
            local.shown.set(time);
            let text = TextEditingController::with_text(self.text(time));
            local.text.replace(text);
        }
        let (typing, typed) = (self.clone(), local.clone());
        let (submitting, submitted) = (self.clone(), local.clone());
        let (leaving, left) = (self.clone(), local.clone());
        let (keys, keyed) = (self.clone(), local.clone());
        let mut input = Input::new(self.label.clone(), local.text.borrow().clone())
            .placeholder(if self.twelve_hours {
                "9:00 AM"
            } else {
                "09:00"
            })
            .enabled(self.enabled)
            .invalid(local.invalid.get())
            .on_change(move |text| typing.read(&typed, &text))
            .on_submit(move |_| submitting.tidy(&submitted))
            .on_key(move |event| {
                match event.code {
                    Code::ArrowUp => keys.go(&keyed, true),
                    Code::ArrowDown => keys.go(&keyed, false),
                    _ => return false,
                }
                true
            });
        if let Some((first, last)) = self.between {
            let (first, last) = (self.text(Some(first)), self.text(Some(last)));
            input = input.description(format!("From {first} to {last}"));
        }
        Focus::new(input)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |focused| {
                if !focused {
                    leaving.tidy(&left);
                }
            })
            .into()
    }
}

impl Local {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            text: RefCell::default(),
            shown: Rc::default(),
            invalid: Signal::new(false),
        })
    }

    fn write(&self, text: String) {
        let field = self.text.borrow();
        if field.text() != text {
            field.set_text(text);
        }
    }
}

impl From<TimeInput> for Widget {
    fn from(value: TimeInput) -> Self {
        Self::with_mounted_value(Local::new, move |local, _| value.build(local))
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
