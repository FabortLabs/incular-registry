# Contribution graph

A calendar of squares, darker on days with more activity.

```sh
cargo incular add kibo/contribution_graph
```

- Works with incular 0.1.6
- Also adds: date, drawing, theme

## Usage

```rust
use crate::ui::{date::Date, kibo::contribution_graph::ContributionGraph};
use incular::prelude::*;

pub fn preview() -> Widget {
    let counts = (0_u32..210).map(|day| {
        let busy = day * 7 % 11;
        if day % 7 < 5 && busy > 2 { busy } else { 0 }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    ContributionGraph::new(start, counts).into()
}
```

## ui/kibo/contribution_graph.rs

```rust
//! A calendar of squares, darker on days with more activity.

use super::super::{
    date::{Date, Weekday},
    drawing::{fade, filling},
    theme::Theme,
};
use incular::{
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::rc::Rc;

const CELL: f32 = 11.0;
const PITCH: f32 = 14.0;
const HEADING: f32 = 18.0;

/// A count for each day in a row, a week to a column.
#[derive(Clone, Debug)]
pub struct ContributionGraph {
    start: Date,
    counts: Rc<[u32]>,
    noun: String,
    week_start: Weekday,
}

impl ContributionGraph {
    /// `counts` has one number for each day from `start`.
    #[must_use]
    pub fn new(start: Date, counts: impl IntoIterator<Item = u32>) -> Self {
        Self {
            start,
            counts: counts.into_iter().collect(),
            noun: "contributions".into(),
            week_start: Weekday::Sunday,
        }
    }

    /// What is counted, in the plural.
    #[must_use]
    pub fn noun(mut self, noun: impl Into<String>) -> Self {
        self.noun = noun.into();
        self
    }

    /// The day in the top row. Defaults to Sunday.
    #[must_use]
    pub const fn week_start(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// The cells above the first day, which stay empty.
    fn before(&self) -> usize {
        self.start.weekday().days_since(self.week_start).into()
    }

    fn date(&self, day: usize) -> Date {
        self.start.add_days(i32::try_from(day).unwrap_or(i32::MAX))
    }

    /// The name of each month above the week where it starts.
    fn months(&self, theme: &Theme) -> Widget {
        let starts = (0..self.counts.len())
            .map(|day| (day, self.date(day)))
            .filter(|(_, date)| date.day() == 1);
        let names = starts.map(|(day, date)| {
            let week = u16::try_from((day + self.before()) / 7).unwrap_or(u16::MAX);
            let name: String = date.month_name().chars().take(3).collect();
            Positioned::new(Text::new(name).style(Theme::small(theme.muted_foreground)))
                .left(f32::from(week) * PITCH)
                .top(0.0)
        });
        SizedBox::new()
            .height(HEADING)
            .child(Stack::new(names))
            .into()
    }

    fn footer(&self, theme: &Theme, total: &str, hovered: Option<usize>) -> Widget {
        let text = hovered.map_or_else(
            || total.to_owned(),
            |day| {
                let count = self.counts.get(day).copied().unwrap_or_default();
                format!("{count} {} on {}", self.noun, self.date(day).long())
            },
        );
        let small = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let key = (0..=LEVELS).map(|level| {
            Container::new()
                .width(CELL)
                .height(CELL)
                .decoration(
                    BoxDecoration::new()
                        .color(shade(theme, level))
                        .border_radius(BorderRadius::circular(2.0)),
                )
                .into()
        });
        let mut children: Vec<Widget> = vec![Expanded::new(small(text)).into()];
        children.push(small("Less".into()).into());
        children.extend(key);
        children.push(small("More".into()).into());
        Row::new(children).spacing(4.0).into()
    }

    fn build(&self, theme: &Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let (before, count) = (self.before(), self.counts.len());
        let weeks = u16::try_from((before + count).div_ceil(7)).unwrap_or(u16::MAX);
        let width = f32::from(weeks).mul_add(PITCH, CELL - PITCH);
        let height = 7.0f32.mul_add(PITCH, CELL - PITCH);
        let most = self.counts.iter().copied().max().unwrap_or_default();
        let cells = Cells {
            before,
            levels: self.counts.iter().map(|day| level(*day, most)).collect(),
            shades: (0..=LEVELS).map(|level| shade(theme, level)).collect(),
        };
        let (enter, leave) = (hovered.clone(), hovered.clone());
        let days = MouseRegion::new(
            SizedBox::new()
                .width(width)
                .height(height)
                .child(filling(cells, draw)),
        )
        .on_hover(move |event| {
            let line =
                |along: f32, most: u16| (0..most).rfind(|line| f32::from(*line) * PITCH <= along);
            let cell = line(event.local_position.x, weeks)
                .zip(line(event.local_position.y, 7))
                .map(|(week, day)| usize::from(week) * 7 + usize::from(day));
            let day = cell.and_then(|cell| cell.checked_sub(before));
            enter.set(day.filter(|day| *day < count));
        })
        .on_exit(move |_| {
            leave.set(None);
        });
        let sum: u64 = self.counts.iter().copied().map(u64::from).sum();
        let total = format!("{sum} {}", self.noun);
        let last = self.date(count.saturating_sub(1));
        let label = format!("{total} from {} to {}", self.start.long(), last.long());
        let graph = Column::new([
            self.months(theme),
            days.into(),
            Padding::new(
                EdgeInsets::only(0.0, 8.0, 0.0, 0.0),
                self.footer(theme, &total, hovered.get()),
            )
            .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(ExcludeSemantics::new(
            SizedBox::new().width(width).child(graph),
        ))
        .role(SemanticRole::Image)
        .label(label)
        .into()
    }
}

/// The darkest shade; 0 is for days without any.
const LEVELS: u8 = 4;

/// The shade of a day with `count`, when the busiest has `most`. Any
/// activity at all shows.
#[must_use]
pub fn level(count: u32, most: u32) -> u8 {
    let quarters = (u64::from(count) * u64::from(LEVELS)).div_ceil(u64::from(most.max(1)));
    u8::try_from(quarters).unwrap_or(LEVELS).min(LEVELS)
}

fn shade(theme: &Theme, level: u8) -> Color {
    if level == 0 {
        theme.muted
    } else {
        fade(theme.primary, f32::from(level) / f32::from(LEVELS))
    }
}

#[derive(PartialEq)]
struct Cells {
    before: usize,
    levels: Rc<[u8]>,
    shades: Rc<[Color]>,
}

fn draw(cells: &Cells, canvas: &mut Canvas, _: Size) {
    for (level, cell) in cells.levels.iter().zip(cells.before..) {
        let [week, day] =
            [cell / 7, cell % 7].map(|line| f32::from(u16::try_from(line).unwrap_or(u16::MAX)));
        let place = Rect::from_origin_size(
            Offset::new(week * PITCH, day * PITCH),
            Size::new(CELL, CELL),
        );
        if let Some(shade) = cells.shades.get(usize::from(*level)) {
            let square = RRect::new(place, CornerRadii::uniform(2.0));
            canvas.draw_rrect(square, &Paint::new().color(*shade));
        }
    }
}

impl From<ContributionGraph> for Widget {
    fn from(value: ContributionGraph) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(&Theme::of(context), hovered),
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
