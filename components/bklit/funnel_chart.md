# Funnel chart

How many are left after each stage.

```sh
cargo incular add bklit/funnel_chart
```

- Works with incular 0.1.6
- Also adds: bklit/caption, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::funnel_chart::FunnelChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let stages = [
        ("Visits", 12_400.0),
        ("Sign-ups", 6_800.0),
        ("Trials", 3_100.0),
        ("Paid", 1_240.0),
    ];
    FunnelChart::new("From visit to purchase", stages).into()
}
```

## ui/bklit/funnel_chart.rs

```rust
//! How many are left after each stage.

use super::{
    super::{
        drawing::{fade, filling},
        evilcharts::chart::{color, float, number},
        theme::Theme,
    },
    caption::{Captioned, Hovered},
};
use incular::{config::StackFit, prelude::*};
use std::rc::Rc;

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct FunnelChart {
    label: String,
    stages: Rc<[(String, f32)]>,
}

impl FunnelChart {
    /// `label` says what the chart shows, for assistive technology. Every
    /// stage is compared to the first.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        stages: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            label: label.into(),
            stages: stages
                .into_iter()
                .map(|(name, value)| {
                    let value = if value.is_finite() { value } else { 0.0 };
                    (name.into(), value.max(0.0))
                })
                .collect(),
        }
    }

    fn share(&self, value: f32) -> String {
        let first = self.stages.first().map_or(0.0, |(_, value)| *value);
        let share = if first > 0.0 { value / first } else { 0.0 };
        format!("{}%", number((share * 1000.0).round() / 10.0))
    }

    fn build(&self) -> Captioned {
        let parts: Rc<[String]> = self
            .stages
            .iter()
            .map(|(name, value)| format!("{name}: {} ({})", number(*value), self.share(*value)))
            .collect();
        let summary = match (self.stages.first(), self.stages.last()) {
            (Some(first), Some(last)) => {
                format!("{} from {} to {}", self.share(last.1), first.0, last.0)
            }
            _ => String::new(),
        };
        let funnel = self.clone();
        Captioned {
            label: self.label.clone(),
            summary,
            parts,
            draw: Rc::new(move |theme, hovered| funnel.lay_out(theme, hovered)),
        }
    }

    fn lay_out(&self, theme: &Theme, hovered: &Hovered) -> Widget {
        let most = self.stages.iter().map(|stage| stage.1).fold(0.0, f32::max);
        let shape = Shape {
            shares: self
                .stages
                .iter()
                .map(|(_, value)| if most > 0.0 { value / most } else { 0.0 })
                .collect(),
            hovered: hovered.get(),
            color: color(theme, 0),
        };
        let columns = self
            .stages
            .iter()
            .enumerate()
            .map(|(index, (name, value))| {
                let line = |text: String, style: TextStyle| {
                    Text::new(text)
                        .style(style)
                        .max_lines(Some(1))
                        .overflow(TextOverflow::Ellipsis)
                        .into()
                };
                let column = Column::new([
                    line(name.clone(), Theme::small(theme.muted_foreground)),
                    line(number(*value), Theme::label(theme.foreground)),
                    Widget::from(Expanded::new(SizedBox::shrink())),
                    line(self.share(*value), Theme::small(theme.muted_foreground)),
                ]);
                Expanded::new(hovered.watch(index, column))
            });
        let layers: [Widget; 2] = [
            Padding::new(EdgeInsets::symmetric(0.0, 44.0), filling(shape, draw)).into(),
            Row::new(columns)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into(),
        ];
        Stack::new(layers).fit(StackFit::Expand).into()
    }
}

#[derive(PartialEq)]
struct Shape {
    shares: Rc<[f32]>,
    hovered: Option<usize>,
    color: Color,
}

fn draw(shape: &Shape, canvas: &mut Canvas, size: Size) {
    const GAP: f32 = 2.0;
    let count = shape.shares.len();
    let width = size.width / float(count.max(1));
    let middle = size.height / 2.0;
    for (index, share) in shape.shares.iter().enumerate() {
        let next = shape.shares.get(index + 1).copied().unwrap_or(*share);
        let faded = shape.hovered.is_some_and(|hovered| hovered != index);
        let strength = if faded { 0.4 } else { 1.0 };
        let (left, right) = (float(index) * width, float(index + 1).mul_add(width, -GAP));
        let bend = f32::midpoint(left, right);
        // A pale halo around a solid core.
        for (reach, opacity) in [(1.0, 0.25), (0.7, 1.0)] {
            // Half a line stays visible where nothing is left.
            let half = |share: f32| (share * middle * reach).max(0.5);
            let (from, to) = (half(*share), half(next));
            let mut path = Path::builder();
            path.move_to(Offset::new(left, middle - from))
                .cubic_to(
                    Offset::new(bend, middle - from),
                    Offset::new(bend, middle - to),
                    Offset::new(right, middle - to),
                )
                .line_to(Offset::new(right, middle + to))
                .cubic_to(
                    Offset::new(bend, middle + to),
                    Offset::new(bend, middle + from),
                    Offset::new(left, middle + from),
                )
                .close();
            let paint = Paint::new().color(fade(shape.color, opacity * strength));
            canvas.draw_path(path.build().into(), &paint, FillRule::NonZero);
        }
    }
}

impl From<FunnelChart> for Widget {
    fn from(value: FunnelChart) -> Self {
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
