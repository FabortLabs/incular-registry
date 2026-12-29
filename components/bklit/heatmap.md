# Heatmap

A grid of cells, stronger where the value is higher.

```sh
cargo incular add bklit/heatmap
```

- Works with incular 0.1.6
- Also adds: bklit/caption, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::heatmap::Heatmap;
use incular::prelude::*;

pub fn preview() -> Widget {
    let hours = ["6", "9", "12", "15", "18", "21"];
    let days = [
        ("Mon", [4.0, 32.0, 41.0, 38.0, 22.0, 9.0]),
        ("Tue", [6.0, 38.0, 47.0, 44.0, 25.0, 8.0]),
        ("Wed", [5.0, 41.0, 52.0, 49.0, 28.0, 11.0]),
        ("Thu", [7.0, 36.0, 45.0, 40.0, 24.0, 12.0]),
        ("Fri", [3.0, 29.0, 33.0, 21.0, 14.0, 17.0]),
    ];
    Heatmap::new("Orders by day and hour", hours, days).into()
}
```

## ui/bklit/heatmap.rs

```rust
//! A grid of cells, stronger where the value is higher.

use super::{
    super::{
        drawing::fade,
        evilcharts::chart::{color, number},
        theme::Theme,
    },
    caption::{Captioned, Hovered},
};
use incular::prelude::*;
use std::{iter::once, rc::Rc};

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct Heatmap {
    label: String,
    columns: Rc<[String]>,
    rows: Rc<[(String, Vec<f32>)]>,
}

impl Heatmap {
    /// `label` says what the chart shows, for assistive technology. Each row
    /// has a value for each column.
    #[must_use]
    pub fn new<V: IntoIterator<Item = f32>>(
        label: impl Into<String>,
        columns: impl IntoIterator<Item = impl Into<String>>,
        rows: impl IntoIterator<Item = (impl Into<String>, V)>,
    ) -> Self {
        Self {
            label: label.into(),
            columns: columns.into_iter().map(Into::into).collect(),
            rows: rows
                .into_iter()
                .map(|(name, values)| (name.into(), values.into_iter().collect()))
                .collect(),
        }
    }

    fn value(&self, row: usize, column: usize) -> f32 {
        let value = self
            .rows
            .get(row)
            .and_then(|(_, values)| values.get(column));
        value.copied().filter(|v| v.is_finite()).unwrap_or_default()
    }

    /// The lowest and the highest value.
    fn range(&self) -> [f32; 2] {
        let cells = (0..self.rows.len())
            .flat_map(|row| (0..self.columns.len()).map(move |column| (row, column)));
        let [low, high] = cells.fold(
            [f32::INFINITY, f32::NEG_INFINITY],
            |[low, high], (row, column)| {
                let value = self.value(row, column);
                [low.min(value), high.max(value)]
            },
        );
        if low <= high { [low, high] } else { [0.0, 0.0] }
    }

    fn build(&self) -> Captioned {
        let [low, high] = self.range();
        let parts = self.rows.iter().enumerate().flat_map(|(row, (name, _))| {
            self.columns
                .iter()
                .enumerate()
                .map(move |(column, heading)| {
                    let value = number(self.value(row, column));
                    format!("{name}, {heading}: {value}")
                })
        });
        let map = self.clone();
        Captioned {
            label: self.label.clone(),
            summary: format!("From {} to {}", number(low), number(high)),
            parts: parts.collect(),
            draw: Rc::new(move |theme, hovered| map.lay_out(theme, hovered)),
        }
    }

    fn lay_out(&self, theme: &Theme, hovered: &Hovered) -> Widget {
        const NAMES: f32 = 48.0;
        const GAP: f32 = 2.0;
        let small = |text: &String| {
            Text::new(text.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let ([low, high], at) = (self.range(), hovered.get());
        let count = self.columns.len();
        let rows = self.rows.iter().enumerate().map(|(row, (name, _))| {
            let cells = (0..count).map(|column| {
                let index = row * count + column;
                let share = if high > low {
                    (self.value(row, column) - low) / (high - low)
                } else {
                    1.0
                };
                let mut decoration = BoxDecoration::new()
                    .color(fade(color(theme, 0), share.mul_add(0.9, 0.1)))
                    .border_radius(BorderRadius::circular(3.0));
                if at == Some(index) {
                    decoration = decoration.border(Border::new(2.0, theme.foreground));
                }
                let cell = Container::new().decoration(decoration);
                Widget::from(Expanded::new(hovered.watch(index, cell)))
            });
            let name = SizedBox::new()
                .width(NAMES)
                .child(Align::new(Alignment::CENTER_LEFT, small(name)));
            let row = Row::new(once(name.into()).chain(cells))
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(GAP);
            Widget::from(Expanded::new(row))
        });
        let headings = self
            .columns
            .iter()
            .map(|heading| Widget::from(Expanded::new(Center::new(small(heading)))));
        let headings =
            Row::new(once(SizedBox::new().width(NAMES).into()).chain(headings)).spacing(GAP);
        Column::new(rows.chain([headings.into()]))
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(GAP)
            .into()
    }
}

impl From<Heatmap> for Widget {
    fn from(value: Heatmap) -> Self {
        value.build().into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
