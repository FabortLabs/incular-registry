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
