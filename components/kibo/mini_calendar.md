# Mini calendar

A few days in a row to pick one from.

```sh
cargo incular add kibo/mini_calendar
```

- Works with incular 0.1.6
- Also adds: button, date, icon, pressable, theme

## Usage

```rust
use crate::ui::{date::Date, kibo::mini_calendar::MiniCalendar, now::now};
use incular::prelude::*;

pub fn preview() -> Widget {
    let selected: Signal<Option<Date>> = Signal::new(None);
    now(move |now| MiniCalendar::new(selected.clone(), now.date()).into())
}
```

## Examples

### Three days

```rust
use crate::ui::{date::Date, kibo::mini_calendar::MiniCalendar, now::now};
use incular::prelude::*;

pub fn three() -> Widget {
    let selected: Signal<Option<Date>> = Signal::new(None);
    now(move |now| {
        MiniCalendar::new(selected.clone(), now.date())
            .days(3)
            .into()
    })
}
```

## ui/kibo/mini_calendar.rs

```rust
//! A few days in a row to pick one from.

use super::super::{
    button::{Button, ButtonVariant},
    date::Date,
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::rc::Rc;

type OnPick = Rc<dyn Fn(Date)>;

#[derive(Clone)]
pub struct MiniCalendar {
    selected: Signal<Option<Date>>,
    start: Date,
    days: u8,
    on_pick: Option<OnPick>,
}

impl MiniCalendar {
    /// Starts with the day `start`, usually today.
    #[must_use]
    pub fn new(selected: Signal<Option<Date>>, start: Date) -> Self {
        Self {
            selected,
            start,
            days: 5,
            on_pick: None,
        }
    }

    /// How many days are shown at once.
    #[must_use]
    pub fn days(mut self, days: u8) -> Self {
        self.days = days;
        self
    }

    #[must_use]
    pub fn on_pick(mut self, callback: impl Fn(Date) + 'static) -> Self {
        self.on_pick = Some(Rc::new(callback));
        self
    }

    fn day(&self, date: Date) -> Widget {
        let chosen = self.selected.get() == Some(date);
        let (selected, on_pick) = (self.selected.clone(), self.on_pick.clone());
        let day = Pressable::new(date.long(), move |theme, state| {
            let fill = match (chosen, state.hovered || state.pressed) {
                (true, _) => theme.primary,
                (false, true) => theme.accent,
                (false, false) => Color::TRANSPARENT,
            };
            let ink = if chosen {
                theme.primary_foreground
            } else {
                theme.foreground
            };
            let quiet = if chosen {
                mix(theme.primary, theme.primary_foreground, 80)
            } else {
                theme.muted_foreground
            };
            let month: String = date.month_name().chars().take(3).collect();
            let lines = Column::new([
                Text::new(month).style(Theme::small(quiet)),
                Text::new(date.day().to_string()).style(Theme::label(ink)),
            ])
            .main_axis_size(MainAxisSize::Min);
            Container::new()
                .width(44.0)
                .padding(EdgeInsets::symmetric(0.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                )
                .child(lines)
                .into()
        });
        day.semantics(move |semantics| semantics.selected(chosen))
            .on_press(move || {
                selected.set(Some(date));
                if let Some(on_pick) = &on_pick {
                    on_pick(date);
                }
            })
            .into()
    }

    fn build(&self, start: &Signal<Date>, theme: &Theme) -> Widget {
        let days = i32::from(self.days);
        let arrow = |label: &str, glyph: Glyph, days: i32| {
            let start = start.clone();
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || start.update(|start| *start = start.add_days(days)))
                .into()
        };
        let first = start.get();
        let shown = (0..days).map(|after| self.day(first.add_days(after)));
        let row = std::iter::once(arrow("Earlier days", Glyph::ChevronLeft, -days))
            .chain(shown)
            .chain([arrow("Later days", Glyph::ChevronRight, days)]);
        Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Row::new(row.collect::<Vec<Widget>>())
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(2.0),
            )
            .into()
    }
}

impl From<MiniCalendar> for Widget {
    fn from(value: MiniCalendar) -> Self {
        let first = value.start;
        Self::with_mounted_value(
            move || Signal::new(first),
            move |start, context| value.build(start, &Theme::of(context)),
        )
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
