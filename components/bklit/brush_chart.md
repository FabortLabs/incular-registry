# Brush chart

A long line chart with a small one under it, on which you choose the part that is shown.

```sh
cargo incular add bklit/brush_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/cartesian, evilcharts/chart, evilcharts/frame, slider, theme

## Usage

```rust
use crate::ui::{bklit::brush_chart::BrushChart, evilcharts::chart::Series};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = (1..=60).map(|day| format!("Day {day}"));
    let visits = |seed: f32| {
        (1_u8..=60).map(move |day| {
            let day = f32::from(day);
            day.mul_add(0.4, seed)
                .sin()
                .mul_add(18.0, (day * 0.13).cos().mul_add(25.0, 80.0 + day))
                .round()
        })
    };
    let series = [
        Series::new("Visitors", visits(0.0)),
        Series::new("Buyers", visits(2.0).map(|visits| (visits * 0.4).round())),
    ];
    BrushChart::new(
        "Visitors and buyers",
        days,
        series,
        Signal::new((14.0, 34.0)),
    )
    .into()
}
```

## ui/bklit/brush_chart.rs

```rust
//! A long line chart with a small one under it, on which you choose the part
//! that is shown.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        cartesian::{Cartesian, Mark},
        chart::{Scale, Series, color, float},
        frame::AXIS_WIDTH,
    },
    slider::Slider,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, sync::Arc};

/// As wide as its parent, which must bound it. The names of the categories
/// must be as many as the values.
#[derive(Clone)]
pub struct BrushChart {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    shown: Signal<(f64, f64)>,
    height: f32,
}

impl BrushChart {
    /// `shown` has the numbers of the first and last category shown, counted
    /// from 0.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
        shown: Signal<(f64, f64)>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            shown,
            height: 200.0,
        }
    }

    /// The height of the large chart.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn range(&self) -> std::ops::Range<usize> {
        let (first, last) = self.shown.get();
        let index = |value: f64| (0..self.categories.len()).find(|index| at(*index) >= value);
        let first = index(first).unwrap_or_default();
        let last = index(last).unwrap_or_else(|| self.categories.len().saturating_sub(1));
        // A line needs two ends.
        let end = (last.max(first + 1) + 1).min(self.categories.len());
        first.min(end)..end
    }

    fn large(&self) -> Widget {
        let range = self.range();
        let series = self.series.iter().map(|series| {
            let values = series.values.get(range.clone()).unwrap_or_default();
            Series::new(series.name.clone(), values.iter().copied())
        });
        let names = self.categories.get(range.clone()).unwrap_or_default();
        let chart = Cartesian::new(
            Mark::Line,
            self.label.clone(),
            names.iter().cloned(),
            series,
        );
        SizedBox::new().height(self.height).child(chart).into()
    }

    fn small(&self, theme: &Theme) -> Widget {
        let count = self.categories.len();
        let range = self.range();
        let part = |index: usize| float(index) / float(count.max(2) - 1);
        let scene = Scene {
            series: self.series.clone(),
            colors: (0..self.series.len())
                .map(|index| color(theme, index))
                .collect(),
            shown: [part(range.start), part(range.end.saturating_sub(1))],
            shade: fade(theme.background, 0.7),
            line: theme.border,
        };
        let names = self.categories.clone();
        let slider = Slider::range("First shown", "Last shown", self.shown.clone())
            .scale(0.0, at(count.saturating_sub(1)), 1.0)
            .say(move |value| {
                let name = (0..names.len()).find(|index| at(*index) >= value);
                let name = name.and_then(|index| names.get(index));
                name.cloned().unwrap_or_default()
            });
        // The ends of the line lie under the middles of the handles.
        let strip = Padding::new(EdgeInsets::symmetric(8.0, 0.0), filling(scene, draw));
        let strip = SizedBox::new().height(40.0).child(strip);
        Column::new([Widget::from(ExcludeSemantics::new(strip)), slider.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

fn at(index: usize) -> f64 {
    f64::from(u32::try_from(index).unwrap_or(u32::MAX))
}

#[derive(PartialEq)]
struct Scene {
    series: Rc<[Series]>,
    colors: Vec<Color>,
    /// The ends of what is shown, from 0 to 1.
    shown: [f32; 2],
    shade: Color,
    line: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let every = scene.series.iter().flat_map(|series| series.values.iter());
    let scale = Scale::fitting(every.copied());
    for (series, color) in scene.series.iter().zip(&scene.colors) {
        let step = size.width / float(series.values.len().max(2) - 1);
        let mut line = Path::builder();
        for index in 0..series.values.len() {
            let y = (1.0 - scale.share(series.at(index))) * size.height;
            let point = Offset::new(float(index) * step, y);
            if index == 0 {
                line.move_to(point);
            } else {
                line.line_to(point);
            }
        }
        let line = Arc::new(line.build());
        canvas.draw_path(line, &stroke(*color, 1.0), FillRule::NonZero);
    }
    let [first, last] = scene.shown.map(|part| part * size.width);
    for (from, to) in [(0.0, first), (last, size.width)] {
        let shade =
            Rect::from_origin_size(Offset::new(from, 0.0), Size::new(to - from, size.height));
        canvas.draw_rect(shade, &Paint::new().color(scene.shade));
    }
    for x in [first, last] {
        let line = stroke(scene.line, 1.0);
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &line);
    }
}

impl From<BrushChart> for Widget {
    fn from(value: BrushChart) -> Self {
        let small = value.clone();
        let large = Builder::new(move |_| value.large());
        let small = Builder::new(move |context| small.small(&Theme::of(context)));
        let small = Padding::new(EdgeInsets::only(AXIS_WIDTH, 0.0, 0.0, 0.0), small);
        Column::new([Self::from(large), small.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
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
