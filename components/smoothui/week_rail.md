# Week rail

What was done on each day of a week, one week after the other.

```sh
cargo incular add smoothui/week_rail
```

- Works with incular 0.1.6
- Also adds: button, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::week_rail::{Week, WeekRail};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2),
        |shown, _| {
            WeekRail::new(
                "Steps",
                [
                    Week::new("2 to 8 March", [0.4, 0.7, 1.0, 0.9, 0.3, 1.0, 0.6]),
                    Week::new("9 to 15 March", [1.0, 1.0, 0.8, 0.5, 0.95, 0.2, 0.7]),
                    Week::new("This week", [0.9, 1.0, 0.65, 1.0, 0.35, 0.0, 0.0]),
                ],
                shown.clone(),
            )
            .into()
        },
    )
}
```

## ui/smoothui/week_rail.rs

```rust
//! What was done on each day of a week, one week after the other.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Seven days from Monday, each with a share from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Week {
    pub name: String,
    pub days: [f32; 7],
}

impl Week {
    #[must_use]
    pub fn new(name: impl Into<String>, days: [f32; 7]) -> Self {
        Self {
            name: name.into(),
            days,
        }
    }
}

const DAYS: [(&str, &str); 7] = [
    ("M", "Monday"),
    ("T", "Tuesday"),
    ("W", "Wednesday"),
    ("T", "Thursday"),
    ("F", "Friday"),
    ("S", "Saturday"),
    ("S", "Sunday"),
];

/// Go through the weeks with its buttons or the left and right arrow keys.
#[derive(Clone)]
pub struct WeekRail {
    label: String,
    weeks: Rc<[Week]>,
    shown: Signal<usize>,
}

impl WeekRail {
    /// The oldest week is the first one.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        weeks: impl IntoIterator<Item = Week>,
        shown: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            weeks: weeks.into_iter().collect(),
            shown,
        }
    }

    fn day(index: usize, share: f32, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 120.0;
        let share = share.clamp(0.0, 1.0);
        let (track, full, part) = (theme.muted, theme.primary, theme.muted_foreground);
        let bar = glide(0.0, share, Duration::from_millis(500), move |share: f32| {
            let color = if share >= 0.995 { full } else { part };
            let corners = BorderRadius::circular(8.0);
            let fill = Container::new().color(color);
            let fill = Positioned::new(fill)
                .left(0.0)
                .right(0.0)
                .bottom(0.0)
                .height(share * HEIGHT);
            let bar = SizedBox::new()
                .height(HEIGHT)
                .child(Container::new().color(track).child(Stack::new([fill])));
            ClipRRect::new(corners, bar).into()
        });
        let (letter, _) = DAYS[index];
        let letter = Text::new(letter)
            .style(Theme::small(theme.muted_foreground))
            .align(TextAlign::Center);
        let day = Column::new([bar, letter.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        Expanded::new(day).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.weeks.len().saturating_sub(1);
        let at = self.shown.get().min(last);
        let Some(week) = self.weeks.get(at) else {
            return SizedBox::shrink().into();
        };
        let button = |label: &str, glyph, to: Option<usize>| {
            let (shown, color) = (self.shown.clone(), theme.foreground);
            Button::icon(label, move |_| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .enabled(to.is_some())
                .on_press(move || {
                    if let Some(to) = to {
                        shown.set(to);
                    }
                })
        };
        let name = Text::new(week.name.clone())
            .style(Theme::label(theme.foreground))
            .align(TextAlign::Center);
        let name = Expanded::new(ExcludeSemantics::new(name));
        let next = (at < last).then_some(at + 1);
        let head = Row::new([
            Widget::from(button("Earlier", Glyph::ChevronLeft, at.checked_sub(1))),
            name.into(),
            button("Later", Glyph::ChevronRight, next).into(),
        ]);
        let days = week.days.iter().enumerate();
        let days = days.map(|(index, share)| Self::day(index, *share, theme));
        let days = Row::new(days).spacing(8.0);
        let days = Widget::from(ExcludeSemantics::new(days));
        let done = DAYS.iter().zip(week.days);
        let done = done.map(|((_, day), share)| format!("{day} {:.0} %", share * 100.0));
        let done = done.collect::<Vec<_>>().join(", ");
        let (name, keys) = (week.name.clone(), self.shown.clone());
        let days = Pressable::new(self.label.clone(), move |_, _| days.clone())
            .radius(theme.radius)
            .semantics(move |semantics| {
                semantics
                    .role(SemanticRole::Image)
                    .value(name.clone())
                    .description(done.clone())
            })
            .on_key(move |event| {
                let to = match event.code {
                    Code::ArrowLeft => at.saturating_sub(1),
                    Code::ArrowRight => (at + 1).min(last),
                    _ => return false,
                };
                keys.set(to);
                true
            });
        Column::new([Widget::from(head), days.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

impl From<WeekRail> for Widget {
    fn from(value: WeekRail) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
