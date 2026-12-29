# Timezone planner

Finds a time to meet for people around the world.

```sh
cargo incular add kokonutui/timezone_planner
```

- Works with incular 0.1.6
- Also adds: button, kokonutui/slot_picker, letters, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::timezone_planner::{Person, TimezonePlanner};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(15 * 60),
        |start, _| {
            let people = [
                Person::new("You", "Lisbon", 0),
                Person::new("Priya", "Mumbai", 330),
                Person::new("Diego", "Bogotá", -300),
            ];
            TimezonePlanner::new(people, start.clone()).into()
        },
    )
}
```

## ui/kokonutui/timezone_planner.rs

```rust
//! Finds a time to meet for people around the world.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    letters::position,
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use super::slot_picker::time;
use incular::{config::Clip, prelude::*, widgets::HitTestBehavior};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Person {
    name: String,
    city: String,
    /// How far their clock is ahead of UTC, in minutes.
    offset: i16,
}

impl Person {
    /// `offset` is how many minutes their clock is ahead of UTC.
    #[must_use]
    pub fn new(name: impl Into<String>, city: impl Into<String>, offset: i16) -> Self {
        Self {
            name: name.into(),
            city: city.into(),
            offset,
        }
    }

    /// The time on their clock at `utc`, in minutes after midnight.
    #[must_use]
    pub fn clock(&self, utc: u16) -> u16 {
        let local = (i32::from(utc) + i32::from(self.offset)).rem_euclid(DAY.into());
        u16::try_from(local).unwrap_or(0)
    }

    /// How good a meeting at `utc` is for them: 2 at work, 1 awake, 0 asleep.
    fn mood(&self, utc: u16) -> u8 {
        match self.clock(utc) / 60 {
            9..=16 => 2,
            7 | 8 | 17..=21 => 1,
            _ => 0,
        }
    }
}

/// The minutes in a day.
const DAY: u16 = 24 * 60;
const STEP: u16 = 30;

/// The best start of a meeting, in minutes after midnight in UTC: at which
/// nobody sleeps if possible, and as many as possible are at work.
#[must_use]
pub fn best(people: &[Person], minutes: u16) -> u16 {
    let score = |start: u16| {
        let moods = people.iter().map(|person| {
            let end = (start + minutes.saturating_sub(1)) % DAY;
            person.mood(start).min(person.mood(end))
        });
        let (awake, sum) = moods.fold((0_u32, 0_u32), |(awake, sum), mood| {
            (awake + u32::from(mood > 0), sum + u32::from(mood))
        });
        (awake, sum)
    };
    // The earliest of the best ones.
    let starts = (0..DAY).step_by(STEP.into()).rev();
    starts.max_by_key(|start| score(*start)).unwrap_or(0)
}

#[derive(Clone)]
pub struct TimezonePlanner {
    people: Rc<[Person]>,
    start: Signal<u16>,
    minutes: u16,
    width: f32,
}

const NAMES: f32 = 104.0;
const ROW: f32 = 54.0;

impl TimezonePlanner {
    /// The hours are those of the first of the `people`. `start` is in minutes
    /// after midnight in UTC.
    #[must_use]
    pub fn new(people: impl IntoIterator<Item = Person>, start: Signal<u16>) -> Self {
        Self {
            people: people.into_iter().collect(),
            start,
            minutes: 60,
            width: 430.0,
        }
    }

    /// How long it takes. Defaults to 60.
    #[must_use]
    pub const fn minutes(mut self, minutes: u16) -> Self {
        self.minutes = minutes;
        self
    }

    /// Defaults to 430.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Midnight for the first person, in UTC.
    fn midnight(&self) -> u16 {
        let offset = self.people.first().map_or(0, |person| person.offset);
        u16::try_from((-i32::from(offset)).rem_euclid(DAY.into())).unwrap_or(0)
    }

    /// Moves the meeting to a time of the day of the first person.
    fn put(&self, along: f32) {
        let last = DAY - self.minutes.min(DAY);
        let steps = (0..=last).step_by(STEP.into());
        let far = |start: &u16| along.mul_add(-f32::from(DAY), f32::from(*start)).abs();
        if let Some(at) = steps.min_by(|a, b| far(a).total_cmp(&far(b))) {
            self.start.set((self.midnight() + at) % DAY);
        }
    }

    fn row(&self, person: &Person, theme: &Theme) -> Widget {
        let start = self.start.get();
        let green = hex(0x0022_c55e);
        let hours = (0..24_u16).map(|at| {
            let color = match person.mood((self.midnight() + at * 60) % DAY) {
                2 => mix(theme.background, green, 65),
                1 => mix(theme.background, green, 22),
                _ => theme.muted,
            };
            let hour = Container::new().color(color);
            Expanded::new(Padding::new(EdgeInsets::symmetric(0.5, 0.0), hour))
        });
        let end = (start + self.minutes) % DAY;
        let clock = format!(
            "{} to {}",
            time(person.clock(start)),
            time(person.clock(end))
        );
        let clock = Text::new(clock).style(Theme::small(theme.muted_foreground));
        let words = Column::new([
            Text::new(person.name.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
            Text::new(person.city.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let hours = SizedBox::new()
            .width(self.width - NAMES)
            .height(18.0)
            .child(Row::new(hours).cross_axis_alignment(CrossAxisAlignment::Stretch));
        let hours = ClipRRect::new(BorderRadius::circular(4.0), hours);
        let right = Column::new([Widget::from(hours), clock.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        let row = Stack::new([
            Positioned::new(SizedBox::new().width(NAMES).child(words)).left(0.0),
            Positioned::new(right).left(NAMES),
        ]);
        SizedBox::new()
            .width(self.width)
            .height(ROW)
            .child(row)
            .into()
    }

    /// The frame around the meeting, over all rows.
    fn frame(&self) -> Widget {
        let day = self.width - NAMES;
        let at = (self.start.get() + DAY - self.midnight()) % DAY;
        let share = |minutes: u16| f32::from(minutes) / f32::from(DAY) * day;
        let (width, height) = (
            share(self.minutes),
            position(self.people.len()).mul_add(ROW, -26.0),
        );
        let keys = self.clone();
        let value = self.people.iter().map(|person| {
            format!(
                "{} for {}",
                time(person.clock(self.start.get())),
                person.name
            )
        });
        let value = value.collect::<Vec<_>>().join(", ");
        let frame = Pressable::new("Start of the meeting", move |theme, _| {
            Container::new()
                .width(width.max(8.0))
                .height(height)
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(2.0, theme.foreground))
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .into()
        })
        .radius(6.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Slider).value(value.clone()))
        .on_key(move |event| {
            let by = match event.code {
                Code::ArrowLeft => DAY - STEP,
                Code::ArrowRight => STEP,
                _ => return false,
            };
            keys.start.update(|start| *start = (*start + by) % DAY);
            true
        });
        Positioned::new(frame)
            .left(NAMES + share(at))
            .top(-4.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.people.iter().map(|person| self.row(person, theme));
        let rows = Column::new(rows).main_axis_size(MainAxisSize::Min);
        let (press, drag, day) = (self.clone(), self.clone(), self.width - NAMES);
        let half = f32::from(self.minutes) / f32::from(DAY) / 2.0;
        let along = move |x: f32| (x - NAMES) / day - half;
        let chart = Stack::new([rows.into(), self.frame()]).clip_behavior(Clip::None);
        let chart = GestureDetector::new(chart)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| press.put(along(event.local_position.x)))
            .on_pan_update(move |event| drag.put(along(event.local_position.x)));
        let chart = SizedBox::new().width(self.width).child(chart);
        let find = self.clone();
        let find = Button::new("Best time")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                find.start.set(best(&find.people, find.minutes));
            });
        let start = self.start.get();
        let asleep = self.people.iter().filter(|person| person.mood(start) == 0);
        let said = match asleep.count() {
            0 => "Everyone is awake".to_owned(),
            1 => "1 person sleeps then".to_owned(),
            count => format!("{count} people sleep then"),
        };
        let said = Text::new(said).style(Theme::text(theme.foreground));
        let said = Semantics::new(said).live_region(true);
        let foot = Row::new([Widget::from(Expanded::new(said)), find.into()]);
        let foot = SizedBox::new().width(self.width).child(foot);
        Column::new([chart, foot])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    }
}

impl From<TimezonePlanner> for Widget {
    fn from(value: TimezonePlanner) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
