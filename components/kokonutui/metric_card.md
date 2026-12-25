# Metric card

A number with its change, and the days behind it.

```sh
cargo incular add kokonutui/metric_card
```

- Works with incular 0.1.6
- Also adds: card, drawing, figures, letters, pointer, theme, toggle_group

## Usage

```rust
use crate::ui::{drawing::scatter, kokonutui::metric_card::MetricCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = (0..60_u16).map(|day| {
        let weekend = if day % 7 < 2 { 0.6 } else { 1.0 };
        let growth = f32::from(day).mul_add(9.0, 700.0);
        let value = scatter(day * 11).mul_add(0.5, 0.75) * weekend * growth;
        let name = if day < 30 {
            format!("Sep {}", day + 1)
        } else {
            format!("Oct {}", day - 29)
        };
        (name, value)
    });
    let card = MetricCard::new("Revenue", days).unit("$");
    SizedBox::new().width(420.0).child(card).into()
}
```

## ui/kokonutui/metric_card.rs

```rust
//! A number with its change, and the days behind it.

use super::super::{
    card::Card,
    drawing::{fade, filling, square, stroke},
    figures::grouped,
    letters::position,
    pointer::following,
    theme::{Theme, hex, mix},
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc};

/// The name of a day, and its value.
type Day = (String, f32);

/// It is compared with as many days before.
#[derive(Clone, Debug)]
pub struct MetricCard {
    label: String,
    unit: String,
    /// The oldest first, each with the name of its day.
    days: Rc<[Day]>,
    periods: Rc<[usize]>,
}

impl MetricCard {
    /// `days` are the name and value of each day, the oldest first. Give
    /// twice as many as the longest period.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        days: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            label: label.into(),
            unit: String::new(),
            days: days
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
            periods: Rc::new([7, 30]),
        }
    }

    /// What is in front of a value, such as "$".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The numbers of days to choose from. Defaults to 7 and 30.
    #[must_use]
    pub fn periods(mut self, periods: impl IntoIterator<Item = usize>) -> Self {
        self.periods = periods.into_iter().collect();
        self
    }

    fn value(&self, value: f32) -> String {
        format!("{}{}", self.unit, grouped(value.into(), 0))
    }

    /// The days of the period, and those before it.
    fn parts(&self, period: usize) -> (&[Day], &[Day]) {
        let start = self.days.len().saturating_sub(period);
        let (before, now) = self.days.split_at(start);
        (now, &before[start.saturating_sub(period)..])
    }

    fn build(&self, chosen: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let period = chosen.get().or_else(|| self.periods.first().copied());
        let (now, before) = self.parts(period.unwrap_or(7));
        let sum = |days: &[Day]| days.iter().map(|(_, value)| *value).sum::<f32>();
        let (total, last) = (sum(now), sum(before));
        let periods = self.periods.iter();
        let periods = periods.map(|days| ToggleItem::new(*days, format!("{days} days")));
        let periods = ToggleGroup::single("Period", chosen.clone(), periods);
        let change = (last > 0.0).then(|| {
            let change = (total / last - 1.0) * 100.0;
            let color = if change < 0.0 {
                hex(0x00ef_4444)
            } else {
                hex(0x0016_a34a)
            };
            let color = mix(color, theme.card_foreground, 25);
            let text = format!("{change:+.1}% on the days before");
            Widget::from(Text::new(text).style(Theme::small(color)))
        });
        let words = [
            Text::new(self.label.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
            Widget::from(
                Text::new(self.value(total)).style(
                    Theme::title(theme.card_foreground)
                        .font_size(28.0)
                        .line_height_absolute(36.0),
                ),
            ),
        ];
        let words = Column::new(words.into_iter().chain(change))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let head = Row::new([Widget::from(Expanded::new(words)), periods.into()])
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let label = format!("{}, {} days", self.label, now.len());
        let chart = Semantics::new(self.chart(now, theme))
            .role(SemanticRole::Image)
            .label(label)
            .exclude_semantics(true);
        let content = Column::new([Widget::from(head), chart.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Card::new().child(content).into()
    }

    fn chart(&self, days: &[Day], theme: &Theme) -> Widget {
        const HEIGHT: f32 = 110.0;
        let (days, color, ring) = (days.to_vec(), hex(0x003b_82f6), theme.card);
        let quiet = Theme::small(theme.muted_foreground);
        let value = self.clone();
        let chart = LayoutBuilder::new(move |_, room| {
            let (width, days) = (room.max_width(), days.clone());
            let (value, quiet) = (value.clone(), quiet.clone());
            following(move |at| {
                let last = position(days.len().saturating_sub(1)).max(1.0);
                let near = at.map(|at| (at.x / width * last).round());
                let index = (0..days.len()).find(|index| near == Some(position(*index)));
                let said = index.map_or_else(
                    || {
                        let names =
                            [days.first(), days.last()].map(|day| day.map_or("", |(name, _)| name));
                        names.join(" to ")
                    },
                    |index| format!("{}: {}", days[index].0, value.value(days[index].1)),
                );
                let line = Line {
                    values: days.iter().map(|(_, value)| *value).collect(),
                    at: index,
                    color,
                    ring,
                };
                let line = SizedBox::new().height(HEIGHT).child(filling(line, draw));
                Column::new([
                    Widget::from(line),
                    Text::new(said).style(quiet.clone()).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0)
                .into()
            })
        });
        // The height of the line below the chart is that of small text.
        SizedBox::new().height(HEIGHT + 24.0).child(chart).into()
    }
}

#[derive(PartialEq)]
struct Line {
    values: Vec<f32>,
    at: Option<usize>,
    color: Color,
    ring: Color,
}

fn draw(line: &Line, canvas: &mut Canvas, size: Size) {
    let most = line.values.iter().copied().fold(f32::EPSILON, f32::max);
    let last = position(line.values.len().saturating_sub(1)).max(1.0);
    let points: Vec<Offset> = line
        .values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let up = value / most * (size.height - 10.0);
            Offset::new(position(index) / last * size.width, size.height - 2.0 - up)
        })
        .collect();
    let mut area = points.clone();
    area.push(Offset::new(size.width, size.height));
    area.push(Offset::new(0.0, size.height));
    let path = |points: &[Offset], closed| {
        let mut path = Path::builder();
        path.add_polygon(points, closed);
        Arc::new(path.build())
    };
    let light = Paint::new().color(fade(line.color, 0.12));
    canvas.draw_path(path(&area, true), &light, FillRule::NonZero);
    canvas.draw_path(
        path(&points, false),
        &stroke(line.color, 2.0),
        FillRule::NonZero,
    );
    if let Some(point) = line.at.and_then(|at| points.get(at)) {
        let rule = stroke(fade(line.color, 0.5), 1.0);
        canvas.draw_line(
            Offset::new(point.x, 0.0),
            Offset::new(point.x, size.height),
            &rule,
        );
        canvas.draw_oval(square(*point, 6.0), &Paint::new().color(line.ring));
        canvas.draw_oval(square(*point, 4.0), &Paint::new().color(line.color));
    }
}

impl From<MetricCard> for Widget {
    fn from(value: MetricCard) -> Self {
        let first = value.periods.first().copied();
        Self::with_mounted_value(
            move || Signal::new(first),
            move |chosen, context| value.build(chosen, &Theme::of(context)),
        )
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
