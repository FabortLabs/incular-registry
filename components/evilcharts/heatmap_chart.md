# Heatmap chart

A calendar with a square for each day, stronger where there is more.

```sh
cargo incular add evilcharts/heatmap_chart
```

- Works with incular 0.1.6
- Also adds: date, drawing, evilcharts/chart, pressable, theme

## Usage

```rust
use crate::ui::{date::Date, drawing::scatter, evilcharts::heatmap_chart::HeatmapChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    chart("Commits").into()
}

fn chart(label: &str) -> HeatmapChart {
    let days = (0_u16..182).map(|day| {
        let much = scatter(day) * 14.0;
        if much < 4.0 { 0.0 } else { much.floor() }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    HeatmapChart::new(label, start, days)
}
```

## Examples

### From Monday

```rust
use crate::ui::{
    date::{Date, Weekday},
    drawing::scatter, evilcharts::heatmap_chart::HeatmapChart, theme::hex,
};
use incular::prelude::*;

pub fn from_monday() -> Widget {
    chart("Orders")
        .week_start(Weekday::Monday)
        .color(hex(0x6a_4c_e2))
        .into()
}

fn chart(label: &str) -> HeatmapChart {
    let days = (0_u16..182).map(|day| {
        let much = scatter(day) * 14.0;
        if much < 4.0 { 0.0 } else { much.floor() }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    HeatmapChart::new(label, start, days)
}
```

### Dots

```rust
use crate::ui::{
    date::Date, drawing::scatter, evilcharts::heatmap_chart::HeatmapChart, theme::hex,
};
use incular::prelude::*;

pub fn dots() -> Widget {
    chart("Commits").round().color(hex(0x25_7d_e0)).into()
}

fn chart(label: &str) -> HeatmapChart {
    let days = (0_u16..182).map(|day| {
        let much = scatter(day) * 14.0;
        if much < 4.0 { 0.0 } else { much.floor() }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    HeatmapChart::new(label, start, days)
}
```

### Levels of your own

Press a day to keep it, and press it again to let it go.

```rust
use crate::ui::{date::Date, drawing::scatter, evilcharts::heatmap_chart::HeatmapChart};
use incular::prelude::*;

pub fn levels() -> Widget {
    chart("Minutes of sport")
        .unit("min")
        .levels([1.0, 4.0, 8.0, 11.0])
        .chosen(Signal::new(Some(40)))
        .into()
}

fn chart(label: &str) -> HeatmapChart {
    let days = (0_u16..182).map(|day| {
        let much = scatter(day) * 14.0;
        if much < 4.0 { 0.0 } else { much.floor() }
    });
    let start = Date::new(2026, 1, 1).unwrap_or(Date::MIN);
    HeatmapChart::new(label, start, days)
}
```

## ui/evilcharts/heatmap_chart.rs

```rust
//! A calendar with a square for each day, stronger where there is more.

use super::{
    super::{
        date::{Date, Weekday},
        drawing::{fade, filling, stroke},
        pressable::Pressable,
        theme::Theme,
    },
    chart::{color, float, number},
};
use incular::{
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::{cell::Cell, rc::Rc};

const CELL: f32 = 12.0;
const PITCH: f32 = 15.0;
const HEADING: f32 = 18.0;
const NAMES: f32 = 30.0;
/// The strongest shade; 0 is for days with nothing.
const STRONGEST: usize = 4;

/// Its size follows from the number of weeks. Point at a day to read it, or
/// go through them with the arrow keys. A press chooses one.
#[derive(Clone)]
pub struct HeatmapChart {
    label: String,
    start: Date,
    values: Rc<[f32]>,
    chosen: Option<Signal<Option<usize>>>,
    look: Look,
    unit: String,
}

#[derive(Clone, Copy, Debug)]
struct Look {
    week_start: Weekday,
    levels: Option<[f32; STRONGEST]>,
    color: Option<Color>,
    round: bool,
}

impl HeatmapChart {
    /// `values` has one number for each day from `start`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        start: Date,
        values: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            label: label.into(),
            start,
            values: values.into_iter().collect(),
            chosen: None,
            look: Look {
                week_start: Weekday::Sunday,
                levels: None,
                color: None,
                round: false,
            },
            unit: String::new(),
        }
    }

    /// Follows each number, such as `km`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The day in the top row. Defaults to Sunday.
    #[must_use]
    pub const fn week_start(mut self, day: Weekday) -> Self {
        self.look.week_start = day;
        self
    }

    /// From which value on each of the four shades is used, the lightest
    /// first. Otherwise they are quarters of the highest value.
    #[must_use]
    pub const fn levels(mut self, levels: [f32; STRONGEST]) -> Self {
        self.look.levels = Some(levels);
        self
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.look.color = Some(color);
        self
    }

    /// Dots in place of squares.
    #[must_use]
    pub const fn round(mut self) -> Self {
        self.look.round = true;
        self
    }

    /// The day that was pressed, counted from 0, is a signal you own.
    #[must_use]
    pub fn chosen(mut self, chosen: Signal<Option<usize>>) -> Self {
        self.chosen = Some(chosen);
        self
    }

    /// The cells above the first day, which stay empty.
    fn before(&self) -> usize {
        let day = self.start.weekday().days_since(self.look.week_start);
        day.into()
    }

    fn date(&self, day: usize) -> Date {
        self.start.add_days(i32::try_from(day).unwrap_or(i32::MAX))
    }

    fn value(&self, day: usize) -> f32 {
        let value = self.values.get(day).copied();
        value.filter(|value| value.is_finite()).unwrap_or_default()
    }

    fn level(&self, value: f32) -> usize {
        if value <= 0.0 {
            return 0;
        }
        let levels = self.look.levels.unwrap_or_else(|| {
            let most = self.values.iter().copied().fold(0.0, f32::max);
            [0.0, 0.25, 0.5, 0.75].map(|share| share * most)
        });
        levels.iter().filter(|level| value >= **level).count()
    }

    fn shade(&self, theme: &Theme, level: usize) -> Color {
        if level == 0 {
            return theme.muted;
        }
        let color = self.look.color.unwrap_or_else(|| color(theme, 1));
        fade(color, [0.0, 0.3, 0.5, 0.75, 1.0][level.min(STRONGEST)])
    }

    fn told(&self, day: usize) -> String {
        let unit = if self.unit.is_empty() { "" } else { " " };
        let value = number(self.value(day));
        format!("{value}{unit}{} on {}", self.unit, self.date(day).long())
    }

    /// The name of each month above the week where it starts.
    fn months(&self, theme: &Theme) -> Widget {
        let days = (0..self.values.len()).map(|day| (day, self.date(day)));
        // A name needs two weeks of room.
        let starts = days.filter(|(day, date)| date.day() == 1 && day + 14 <= self.values.len());
        let names = starts.map(|(day, date)| {
            let week = (day + self.before()) / 7;
            let name: String = date.month_name().chars().take(3).collect();
            Positioned::new(Text::new(name).style(Theme::small(theme.muted_foreground)))
                .left(float(week).mul_add(PITCH, NAMES))
                .top(0.0)
        });
        let names = Stack::new(names);
        SizedBox::new().height(HEADING).child(names).into()
    }

    /// The names of every second day.
    fn days(&self, theme: &Theme) -> Widget {
        let rows = Weekday::ALL
            .iter()
            .map(|day| (usize::from(day.days_since(self.look.week_start)), day))
            .filter(|(row, _)| row % 2 == 1)
            .map(|(row, day)| {
                let name: String = day.name().chars().take(3).collect();
                let name = Text::new(name).style(
                    Theme::small(theme.muted_foreground)
                        .font_size(10.0)
                        .line_height_absolute(CELL),
                );
                Positioned::new(name).top(float(row) * PITCH).left(0.0)
            });
        SizedBox::new()
            .width(NAMES)
            .height(7.0 * PITCH)
            .child(Stack::new(rows))
            .into()
    }

    fn footer(&self, theme: &Theme, day: Option<usize>) -> Widget {
        let small = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let sum: f32 = (0..self.values.len()).map(|day| self.value(day)).sum();
        let text = day.map_or_else(
            || format!("{} {}", number(sum), self.unit).trim_end().into(),
            |day| self.told(day),
        );
        let key = (0..=STRONGEST).map(|level| {
            let radius = if self.look.round { CELL / 2.0 } else { 3.0 };
            let look = BoxDecoration::new()
                .color(self.shade(theme, level))
                .border_radius(BorderRadius::circular(radius));
            Container::new()
                .width(CELL)
                .height(CELL)
                .decoration(look)
                .into()
        });
        let mut parts: Vec<Widget> = vec![Expanded::new(small(text)).into()];
        parts.push(small("Less".into()).into());
        parts.extend(key);
        parts.push(small("More".into()).into());
        Row::new(parts).spacing(4.0).into()
    }

    fn build(&self, theme: &Theme, local: &Local) -> Widget {
        let (before, count) = (self.before(), self.values.len());
        let weeks = (before + count).div_ceil(7);
        let size = Size::new(
            float(weeks).mul_add(PITCH, CELL - PITCH),
            7.0_f32.mul_add(PITCH, CELL - PITCH),
        );
        let chosen = self.chosen.as_ref().and_then(Signal::get);
        let shown = local.hovered.get().or(chosen);
        let cells = Cells {
            before,
            colors: (0..count)
                .map(|day| self.shade(theme, self.level(self.value(day))))
                .collect(),
            round: self.look.round,
            chosen,
            ring: theme.foreground,
        };
        let (enter, leave) = (local.clone(), local.clone());
        let days = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(filling(cells, draw));
        let days = MouseRegion::new(days)
            .on_hover(move |event| {
                let at = event.local_position;
                let day = cell(at, weeks).and_then(|cell| cell.checked_sub(before));
                enter.under(day.filter(|day| *day < count));
            })
            .on_exit(move |_| leave.under(None));
        let row = Row::new([self.days(theme), days.into()]).main_axis_size(MainAxisSize::Min);
        let chart = Column::new([
            self.months(theme),
            row.into(),
            Padding::new(
                EdgeInsets::only(NAMES, 8.0, 0.0, 0.0),
                self.footer(theme, shown),
            )
            .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let chart = SizedBox::new().width(size.width + NAMES).child(chart);
        self.operated(chart, local, shown)
    }

    /// Lets keys and presses choose a day.
    fn operated(&self, chart: SizedBox, local: &Local, shown: Option<usize>) -> Widget {
        let value = self.told(shown.unwrap_or_default());
        let chart: Widget = ExcludeSemantics::new(chart).into();
        let (count, keys) = (self.values.len(), local.clone());
        let (press, chosen) = (local.clone(), self.chosen.clone());
        let now = shown.unwrap_or_default();
        Pressable::new(self.label.clone(), move |_, _| chart.clone())
            .radius(6.0)
            .semantics(move |semantics| semantics.value(value.clone()))
            .on_key(move |event| {
                let to = match event.code {
                    Code::ArrowLeft => now.saturating_sub(7),
                    Code::ArrowRight => now + 7,
                    Code::ArrowUp => now.saturating_sub(1),
                    Code::ArrowDown => now + 1,
                    _ => return false,
                };
                keys.hovered.set(Some(to.min(count.saturating_sub(1))));
                true
            })
            .on_press(move || {
                let day = press.hovered.get_untracked();
                if let (Some(chosen), Some(day)) = (&chosen, day) {
                    let same = chosen.get_untracked() == Some(day);
                    chosen.set((!same).then_some(day));
                }
            })
            .into()
    }
}

#[derive(Clone)]
struct Local {
    hovered: Signal<Option<usize>>,
    /// The day that the pointer itself is on, which keys do not move.
    pointed: Rc<Cell<Option<usize>>>,
}

impl Local {
    fn under(&self, day: Option<usize>) {
        if self.pointed.replace(day) != day {
            self.hovered.set(day);
        }
    }
}

/// Which cell is at a place, counted down and then to the right.
fn cell(at: Offset, weeks: usize) -> Option<usize> {
    let line = |along: f32, most| (0..most).rfind(|line| float(*line) * PITCH <= along);
    let week = line(at.x, weeks)?;
    line(at.y, 7).map(|day| week * 7 + day)
}

#[derive(PartialEq)]
struct Cells {
    before: usize,
    colors: Rc<[Color]>,
    round: bool,
    chosen: Option<usize>,
    ring: Color,
}

fn draw(cells: &Cells, canvas: &mut Canvas, _: Size) {
    let radius = if cells.round { CELL / 2.0 } else { 3.0 };
    for (day, color) in cells.colors.iter().enumerate() {
        let cell = day + cells.before;
        let place = Offset::new(float(cell / 7) * PITCH, float(cell % 7) * PITCH);
        let square = Rect::from_origin_size(place, Size::new(CELL, CELL));
        let square = RRect::new(square, CornerRadii::uniform(radius));
        canvas.draw_rrect(square, &Paint::new().color(*color));
        if cells.chosen == Some(day) {
            canvas.draw_rrect(square, &stroke(cells.ring, 1.5));
        }
    }
}

impl From<HeatmapChart> for Widget {
    fn from(value: HeatmapChart) -> Self {
        Self::with_mounted_value(
            || Local {
                hovered: Signal::new(None),
                pointed: Rc::default(),
            },
            move |local, context| value.build(&Theme::of(context), local),
        )
    }
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
