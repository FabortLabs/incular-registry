# Chart card

A chart with its title, and buttons for how far back it goes.

```sh
cargo incular add blocks/chart_card
```

- Works with incular 0.1.6
- Also adds: modal, theme, toggle_group

## Usage

```rust
use crate::ui::{blocks::chart_card::ChartCard, chart::{Chart, ChartCurve, ChartSeries}};
use incular::prelude::*;

const DAYS: [&str; 28] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28",
];

const DESKTOP: [f32; 28] = [
    222.0, 97.0, 167.0, 242.0, 373.0, 301.0, 245.0, 409.0, 59.0, 261.0, 327.0, 292.0, 342.0, 137.0,
    120.0, 138.0, 446.0, 364.0, 243.0, 89.0, 137.0, 224.0, 138.0, 387.0, 215.0, 75.0, 383.0, 315.0,
];

const PHONE: [f32; 28] = [
    150.0, 180.0, 120.0, 260.0, 290.0, 340.0, 180.0, 320.0, 110.0, 190.0, 350.0, 210.0, 380.0,
    220.0, 170.0, 190.0, 360.0, 410.0, 180.0, 150.0, 200.0, 170.0, 230.0, 290.0, 250.0, 130.0,
    420.0, 240.0,
];

pub fn preview() -> Widget {
    let ranges = [(28, "4 weeks"), (14, "2 weeks"), (7, "1 week")];
    let card = ChartCard::new("Visitors", ranges, |days| {
        let from = DAYS.len() - days;
        let series = [
            ChartSeries::area("Desktop", DESKTOP.into_iter().skip(from)),
            ChartSeries::area("Phone", PHONE.into_iter().skip(from)),
        ];
        Chart::new("Visitors per day", DAYS.into_iter().skip(from), series)
            .curve(ChartCurve::Smooth)
            .stacked()
            .into()
    })
    .description("Everyone who came in February");
    Padding::new(EdgeInsets::all(8.0), card).into()
}
```

## ui/blocks/chart_card.rs

```rust
//! A chart with its title, and buttons for how far back it goes.

use super::super::{
    modal::heading,
    theme::Theme,
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct ChartCard<T> {
    title: String,
    description: Option<String>,
    ranges: Vec<(T, String)>,
    chart: Rc<dyn Fn(&T) -> Widget>,
    height: f32,
}

impl<T: Clone + PartialEq + 'static> ChartCard<T> {
    /// `ranges` are the choices and what their buttons say, and `chart` draws
    /// one of them. It starts with the first.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        ranges: impl IntoIterator<Item = (T, impl Into<String>)>,
        chart: impl Fn(&T) -> Widget + 'static,
    ) -> Self {
        let ranges = ranges.into_iter();
        Self {
            title: title.into(),
            description: None,
            ranges: ranges.map(|(range, label)| (range, label.into())).collect(),
            chart: Rc::new(chart),
            height: 260.0,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The height of the chart. Defaults to 260.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, theme: Theme, range: &Signal<Option<T>>) -> Widget {
        let heading = heading(&theme, &self.title, self.description.as_deref());
        let items = self
            .ranges
            .iter()
            .map(|(range, label)| ToggleItem::new(range.clone(), label.clone()));
        let choice = ToggleGroup::single("How far back", range.clone(), items);
        let choice: Widget = choice.into();
        // Beside the title, or under it.
        let top = LayoutBuilder::new(move |_, constraints| {
            if constraints.max_width() < 520.0 {
                return Column::new([heading.clone(), choice.clone()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(12.0)
                    .into();
            }
            Row::new([Expanded::new(heading.clone()).into(), choice.clone()])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(16.0)
                .into()
        });
        let shown = range.get();
        let first = || self.ranges.first().map(|(range, _)| range.clone());
        let chart = shown.or_else(first).map(|range| (self.chart)(&range));
        let mut parts: Vec<Widget> = vec![top.into()];
        parts.extend(chart.map(|chart| SizedBox::new().height(self.height).child(chart).into()));
        let content = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(20.0);
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(content)
            .into()
    }
}

impl<T: Clone + PartialEq + 'static> From<ChartCard<T>> for Widget {
    fn from(value: ChartCard<T>) -> Self {
        let first = value.ranges.first().map(|(range, _)| range.clone());
        Self::with_mounted_value(
            move || Signal::new(first.clone()),
            move |range, context| value.build(Theme::of(context), range),
        )
    }
}

// Adapted from shadcn/ui, <https://github.com/shadcn-ui/ui>, under the MIT License:
//
// Copyright (c) 2023 shadcn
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
