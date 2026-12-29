# Single bars

What the charts with a single row of bars share.

```sh
cargo incular add evilcharts/single_bars
```

- Works with incular 0.1.6
- Also adds: evilcharts/chart, theme

## ui/evilcharts/single_bars.rs

```rust
//! What the charts with a single row of bars share.

use super::{
    super::theme::Theme,
    chart::{Series, description, float},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::rc::Rc;

/// A name and a value for each bar. Values below 0 count as 0.
#[derive(Clone, Debug)]
pub struct Bars {
    pub label: String,
    pub names: Rc<[String]>,
    pub values: Rc<[f32]>,
}

impl Bars {
    pub fn new(label: String, bars: impl IntoIterator<Item = (impl Into<String>, f32)>) -> Self {
        let bars = bars.into_iter();
        let bars = bars.map(|(name, value)| {
            let value = if value.is_finite() { value } else { 0.0 };
            (name.into(), value.max(0.0))
        });
        let (names, values): (Vec<String>, Vec<f32>) = bars.unzip();
        Self {
            label,
            names: names.into(),
            values: values.into(),
        }
    }

    /// The place of the highest one.
    #[must_use]
    pub fn best(&self) -> Option<usize> {
        let values = self.values.iter().enumerate();
        let best = values.max_by(|(_, one), (_, other)| one.total_cmp(other));
        best.map(|(place, _)| place)
    }

    /// The highest value, or 1 if there is none.
    #[must_use]
    pub fn most(&self) -> f32 {
        let most = self.values.iter().copied().fold(0.0, f32::max);
        if most > 0.0 { most } else { 1.0 }
    }

    /// Each value as a part of the highest one, from 0 to 1.
    #[must_use]
    pub fn shares(&self) -> Rc<[f32]> {
        let most = self.most();
        self.values.iter().map(|value| value / most).collect()
    }

    /// `marks` over the names of the bars. `hovered` is the one under the
    /// pointer.
    #[must_use]
    pub fn framed(&self, theme: &Theme, marks: Widget, hovered: &Signal<Option<usize>>) -> Widget {
        let count = self.names.len();
        let (enter, leave) = (hovered.clone(), hovered.clone());
        let marks = LayoutBuilder::new(move |_, room| {
            let band = room.max_width() / float(count.max(1));
            let (enter, leave) = (enter.clone(), leave.clone());
            MouseRegion::new(marks.clone())
                .on_hover(move |event| {
                    let x = event.local_position.x;
                    enter.set((0..count).rfind(|at| float(*at) * band <= x));
                })
                .on_exit(move |_| {
                    leave.set(None);
                })
                .into()
        });
        let style = Theme::small(theme.muted_foreground);
        let names = self.names.iter().map(|name| {
            let short: String = name.chars().take(3).collect();
            let name = Text::new(short)
                .style(style.clone())
                .align(TextAlign::Center)
                .max_lines(Some(1));
            Expanded::new(name)
        });
        Column::new([Widget::from(Expanded::new(marks)), Row::new(names).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }

    /// Reads as a picture of the values.
    #[must_use]
    pub fn told(&self, chart: impl Into<Widget>) -> Widget {
        let series = [Series::new("", self.values.iter().copied())];
        Semantics::new(ExcludeSemantics::new(chart.into()))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(description(&self.names, &series).replace(":  ", ": "))
            .into()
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
