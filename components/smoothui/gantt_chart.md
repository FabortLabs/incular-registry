# Gantt chart

A plan as bars on a calendar, with how much of each is done.

```sh
cargo incular add smoothui/gantt_chart
```

- Works with incular 0.1.6
- Also adds: date, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::{date::Date, smoothui::gantt_chart::{GanttChart, Task}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    GanttChart::new(
        "Launch plan",
        [
            Task::new("Research", day(3, 2), day(3, 11)).done(1.0),
            Task::new("Design", day(3, 9), day(3, 24)).done(0.6),
            Task::new("Build", day(3, 18), day(4, 10)).done(0.2),
            Task::new("Launch", day(4, 13), day(4, 17)),
        ],
    )
    .today(day(3, 19))
    .names(80.0)
    .into()
}
```

## ui/smoothui/gantt_chart.rs

```rust
//! A plan as bars on a calendar, with how much of each is done.

use super::super::{
    date::{Date, Weekday},
    drawing::{fade, filling},
    evilcharts::chart::color,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// One row of the plan, from its first to its last day.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    name: String,
    first: Date,
    last: Date,
    done: f32,
}

impl Task {
    /// The days may be given in either order.
    #[must_use]
    pub fn new(name: impl Into<String>, first: Date, last: Date) -> Self {
        Self {
            name: name.into(),
            first: first.min(last),
            last: last.max(first),
            done: 0.0,
        }
    }

    /// From 0 to 1.
    #[must_use]
    pub const fn done(mut self, done: f32) -> Self {
        self.done = if done.is_nan() {
            0.0
        } else {
            done.clamp(0.0, 1.0)
        };
        self
    }
}

const ROW: f32 = 40.0;
const HEADER: f32 = 28.0;

/// It is as wide as its parent and shows the weeks of all its tasks.
#[derive(Clone)]
pub struct GanttChart {
    label: String,
    tasks: Rc<[Task]>,
    today: Option<Date>,
    names: f32,
}

impl GanttChart {
    /// `label` names the plan for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, tasks: impl IntoIterator<Item = Task>) -> Self {
        Self {
            label: label.into(),
            tasks: tasks.into_iter().collect(),
            today: None,
            names: 120.0,
        }
    }

    /// Marks a day with a line.
    #[must_use]
    pub const fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// The room for the names. The default is 120.
    #[must_use]
    pub const fn names(mut self, width: f32) -> Self {
        self.names = width;
        self
    }

    /// The Monday it starts on and how many weeks it has.
    fn weeks(&self) -> (Date, i32) {
        let first = self.tasks.iter().map(|task| task.first).min();
        let last = self.tasks.iter().map(|task| task.last).max();
        let (Some(first), Some(last)) = (first, last) else {
            return (Date::MIN, 1);
        };
        let start = first.add_days(-i32::from(first.weekday().days_since(Weekday::Monday)));
        (start, start.days_until(last) / 7 + 1)
    }

    fn row(&self, theme: &Theme, task: &Task) -> Widget {
        let percent = (task.done * 100.0).round();
        let name = Text::new(task.name.clone())
            .style(Theme::label(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let line = Container::new()
            .width(self.names)
            .height(ROW)
            .alignment(Alignment::CENTER_LEFT)
            .child(name);
        Semantics::new(ExcludeSemantics::new(line))
            .role(SemanticRole::ListItem)
            .label(format!(
                "{}: {} to {}, {percent}% done",
                task.name,
                task.first.long(),
                task.last.long()
            ))
            .into()
    }

    /// The first day of every week that has the room for it.
    fn header(theme: Theme, start: Date, weeks: i32) -> Widget {
        const WIDTH: f32 = 56.0;
        let header = LayoutBuilder::new(move |_, constraints| {
            let week = constraints.max_width() / float(weeks);
            let mut every = 1;
            while float(every) * week < WIDTH && every < weeks {
                every += 1;
            }
            let labels = (0..weeks).filter(|week| week % every == 0).map(|index| {
                let date = start.add_days(index * 7);
                let month: String = date.month_name().chars().take(3).collect();
                let label = Text::new(format!("{month} {}", date.day()))
                    .style(Theme::small(theme.muted_foreground))
                    .max_lines(Some(1));
                Widget::from(
                    Positioned::new(label)
                        .left(float(index).mul_add(week, 4.0))
                        .top(4.0),
                )
            });
            Stack::new(labels).into()
        });
        SizedBox::new().height(HEADER).child(header).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (start, weeks) = self.weeks();
        let days = float(weeks * 7);
        let share = |day: i32| float(day) / days;
        let bars = self.tasks.iter().enumerate().map(|(index, task)| Bar {
            from: share(start.days_until(task.first)),
            to: share(start.days_until(task.last) + 1),
            done: task.done,
            color: color(theme, index),
        });
        let plan = Plan {
            weeks,
            bars: bars.collect(),
            today: self
                .today
                .map(|today| (float(start.days_until(today)) + 0.5) / days)
                .filter(|place| (0.0..=1.0).contains(place)),
            line: theme.border,
            now: theme.foreground,
        };
        let height = ROW * float(i32::try_from(self.tasks.len()).unwrap_or(i32::MAX));
        let names = Column::new(self.tasks.iter().map(|task| self.row(theme, task)))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let names = Semantics::new(names)
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let chart = Column::new([
            Self::header(*theme, start, weeks),
            SizedBox::new()
                .height(height)
                .child(filling(plan, draw))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        // A calendar runs from left to right in every language here.
        let chart = Directionality::new(TextDirection::Ltr, ExcludeSemantics::new(chart));
        Row::new([
            Padding::new(EdgeInsets::only(0.0, HEADER, 0.0, 0.0), names).into(),
            Widget::from(Expanded::new(chart)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .into()
    }
}

/// A count of days or weeks; plans are shorter than 65,535 days.
fn float(count: i32) -> f32 {
    let size = f32::from(u16::try_from(count.unsigned_abs()).unwrap_or(u16::MAX));
    if count < 0 { -size } else { size }
}

/// Places are parts of the whole width.
#[derive(PartialEq)]
struct Bar {
    from: f32,
    to: f32,
    done: f32,
    color: Color,
}

#[derive(PartialEq)]
struct Plan {
    weeks: i32,
    bars: Vec<Bar>,
    today: Option<f32>,
    line: Color,
    now: Color,
}

fn draw(plan: &Plan, canvas: &mut Canvas, size: Size) {
    const HEIGHT: f32 = 22.0;
    let down = |x: f32, color: Color, width: f32, canvas: &mut Canvas| {
        let paint = Paint::new().color(color).stroke().stroke_width(width);
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &paint);
    };
    let week = size.width / float(plan.weeks);
    for index in 0..plan.weeks {
        down(float(index) * week, plan.line, 1.0, canvas);
    }
    let mut top = (ROW - HEIGHT) / 2.0;
    for bar in &plan.bars {
        let place = |part: f32| {
            let width = (bar.to - bar.from) * size.width;
            Rect::from_origin_size(
                Offset::new(bar.from.mul_add(size.width, 1.0), top),
                Size::new(width.mul_add(part, -2.0).max(0.0), HEIGHT),
            )
        };
        let whole = RRect::uniform(place(1.0), 6.0);
        canvas.draw_rrect(whole, &Paint::new().color(fade(bar.color, 0.3)));
        if bar.done > 0.0 {
            canvas.draw_rrect(
                RRect::uniform(place(bar.done), 6.0),
                &Paint::new().color(bar.color),
            );
        }
        top += ROW;
    }
    if let Some(today) = plan.today {
        down(today * size.width, plan.now, 2.0, canvas);
    }
}

impl From<GanttChart> for Widget {
    fn from(value: GanttChart) -> Self {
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
