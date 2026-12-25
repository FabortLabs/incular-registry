# Slot picker

Books a time: a day, a length, and one of the free times.

```sh
cargo incular add kokonutui/slot_picker
```

- Works with incular 0.1.6
- Also adds: button, pressable, theme, toggle_group

## Usage

```rust
use crate::ui::kokonutui::slot_picker::{SlotDay, SlotPicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        SlotDay::new("Mon", "12", [(540, 660), (840, 960)]),
        SlotDay::new("Tue", "13", [(600, 690)]),
        SlotDay::new("Wed", "14", []),
        SlotDay::new("Thu", "15", [(540, 720)]),
        SlotDay::new("Fri", "16", [(780, 900)]),
    ];
    SizedBox::new()
        .width(380.0)
        .child(SlotPicker::new(days, |_| {}))
        .into()
}
```

## ui/kokonutui/slot_picker.rs

```rust
//! Books a time: a day, a length, and one of the free times.

use super::super::{
    button::Button,
    pressable::Pressable,
    theme::Theme,
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::prelude::*;
use std::rc::Rc;

/// A day with the times at which it is free, from and to in minutes after
/// midnight.
#[derive(Clone, Debug)]
pub struct SlotDay {
    name: String,
    date: String,
    free: Vec<(u16, u16)>,
}

impl SlotDay {
    /// `name` is like "Mon" and `date` like "12".
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        date: impl Into<String>,
        free: impl IntoIterator<Item = (u16, u16)>,
    ) -> Self {
        Self {
            name: name.into(),
            date: date.into(),
            free: free.into_iter().collect(),
        }
    }

    /// The times at which something of a length fits, every half hour.
    #[must_use]
    pub fn starts(&self, minutes: u16) -> Vec<u16> {
        let spans = self.free.iter();
        let starts = spans.flat_map(|(from, to)| {
            (*from..*to)
                .step_by(30)
                .filter(move |start| start + minutes <= *to)
        });
        starts.collect()
    }
}

/// What was booked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slot {
    /// Counted from the first day.
    pub day: usize,
    /// In minutes after midnight.
    pub start: u16,
    pub minutes: u16,
}

type OnBook = Rc<dyn Fn(Slot)>;

#[derive(Clone)]
pub struct SlotPicker {
    days: Rc<[SlotDay]>,
    lengths: Rc<[u16]>,
    on_book: OnBook,
}

struct Local {
    day: Signal<usize>,
    length: Signal<Option<u16>>,
    start: Signal<Option<u16>>,
}

/// `minutes` after midnight as a time: "9:30".
#[must_use]
pub fn time(minutes: u16) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

impl SlotPicker {
    #[must_use]
    pub fn new(days: impl IntoIterator<Item = SlotDay>, on_book: impl Fn(Slot) + 'static) -> Self {
        Self {
            days: days.into_iter().collect(),
            lengths: Rc::new([30, 60]),
            on_book: Rc::new(on_book),
        }
    }

    /// The lengths to choose from, in minutes. Defaults to 30 and 60.
    #[must_use]
    pub fn lengths(mut self, lengths: impl IntoIterator<Item = u16>) -> Self {
        self.lengths = lengths.into_iter().collect();
        self
    }

    /// Something to choose, which stands out when it is chosen.
    fn choice(
        label: String,
        on: bool,
        enabled: bool,
        lines: Vec<String>,
        press: impl Fn() + 'static,
    ) -> Widget {
        Pressable::new(label, move |theme, state| {
            let (fill, color, edge) = if on {
                (theme.primary, theme.primary_foreground, theme.primary)
            } else if state.hovered {
                (theme.accent, theme.accent_foreground, theme.input)
            } else {
                (theme.background, theme.foreground, theme.input)
            };
            let last = lines.len() - 1;
            let lines = lines.iter().enumerate().map(|(index, line)| {
                let style = if index == last {
                    Theme::label(color)
                } else {
                    Theme::small(color)
                };
                Text::new(line.clone()).style(style)
            });
            let lines = Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .spacing(2.0);
            let light = if enabled { 1.0 } else { 0.4 };
            let button = Container::new()
                .padding(EdgeInsets::symmetric(14.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, edge))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(lines);
            Opacity::new(light, button).into()
        })
        .enabled(enabled)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(press)
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let minutes = local.length.get().or_else(|| self.lengths.first().copied());
        let minutes = minutes.unwrap_or(30);
        let day = local.day.get();
        let days = self.days.iter().enumerate().map(|(index, one)| {
            let (choose, clear) = (local.day.clone(), local.start.clone());
            let label = format!("{} {}", one.name, one.date);
            let lines = vec![one.name.clone(), one.date.clone()];
            let free = !one.starts(minutes).is_empty();
            Self::choice(label, index == day, free, lines, move || {
                choose.set(index);
                clear.set(None);
            })
        });
        let days = Wrap::new(days).spacing(8.0).run_spacing(8.0);
        let lengths = self
            .lengths
            .iter()
            .map(|minutes| ToggleItem::new(*minutes, format!("{minutes} min")));
        let lengths = ToggleGroup::single("Length", local.length.clone(), lengths);
        let starts = self.days.get(day).map(|day| day.starts(minutes));
        let starts = starts.unwrap_or_default();
        // A chosen time may not fit any more, after the length changed.
        let start = local.start.get().filter(|start| starts.contains(start));
        let times: Vec<Widget> = starts
            .iter()
            .map(|at| {
                let (choose, at) = (local.start.clone(), *at);
                Self::choice(
                    time(at),
                    start == Some(at),
                    true,
                    vec![time(at)],
                    move || {
                        choose.set(Some(at));
                    },
                )
            })
            .collect();
        let times: Widget = if times.is_empty() {
            Text::new("Nothing is free on this day.")
                .style(Theme::text(theme.muted_foreground))
                .into()
        } else {
            Wrap::new(times).spacing(8.0).run_spacing(8.0).into()
        };
        let book = self.on_book.clone();
        let label = start.map_or_else(
            || "Choose a time".to_owned(),
            |start| format!("Book {} to {}", time(start), time(start + minutes)),
        );
        let button = Button::new(label)
            .enabled(start.is_some())
            .on_press(move || {
                if let Some(start) = start {
                    book(Slot {
                        day,
                        start,
                        minutes,
                    });
                }
            });
        Column::new([
            Widget::from(days),
            Align::new(Alignment::CENTER_LEFT, lengths)
                .height_factor(1.0)
                .into(),
            times,
            button.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0)
        .into()
    }
}

impl From<SlotPicker> for Widget {
    fn from(value: SlotPicker) -> Self {
        let first = value.lengths.first().copied();
        let local = move || Local {
            day: Signal::new(0),
            length: Signal::new(first),
            start: Signal::new(None),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
