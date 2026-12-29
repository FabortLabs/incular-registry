# Pie chart

The parts of a whole, as slices of a ring.

```sh
cargo incular add evilcharts/pie_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let browsers = [
        ("Chrome", 275.0),
        ("Safari", 200.0),
        ("Firefox", 187.0),
        ("Edge", 173.0),
    ];
    PieChart::new("Visitors by browser", browsers)
        .center("835", "visitors")
        .into()
}
```

## Examples

### Thickness

```rust
use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

pub fn thickness() -> Widget {
    let plans = [("Free", 412.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .size(160.0)
        .thickness(16.0)
        .into()
}
```

### Names beside it

```rust
use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

pub fn named() -> Widget {
    let plans = [
        ("Free", 212.0),
        ("Team", 188.0),
        ("Company", 144.0),
        ("School", 90.0),
    ];
    PieChart::new("Customers by plan", plans).named().into()
}
```

### Apart and glowing

```rust
use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

/// Thickness
pub fn thickness() -> Widget {
    let plans = [("Free", 412.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .size(160.0)
        .thickness(16.0)
        .into()
}

pub fn glowing() -> Widget {
    let plans = [("Free", 212.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .thickness(18.0)
        .gap(10.0)
        .glows()
        .into()
}
```

### Full

```rust
use crate::ui::evilcharts::pie_chart::PieChart;
use incular::prelude::*;

/// Thickness
pub fn thickness() -> Widget {
    let plans = [("Free", 412.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .size(160.0)
        .thickness(16.0)
        .into()
}

pub fn full() -> Widget {
    let plans = [("Free", 212.0), ("Team", 188.0), ("Company", 64.0)];
    PieChart::new("Customers by plan", plans)
        .thickness(90.0)
        .into()
}
```

## ui/evilcharts/pie_chart.rs

```rust
//! The parts of a whole, as slices of a ring.

use super::{
    super::{
        drawing::{center, drawing, square},
        motion::glide,
        theme::Theme,
    },
    chart::{color, legend, number},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    time::Duration,
};

/// Keep it to a handful of slices; bars compare many values better.
#[derive(Clone, Debug)]
pub struct PieChart {
    label: String,
    slices: Rc<[(String, f32)]>,
    size: f32,
    thickness: f32,
    center: Option<(String, String)>,
    gap: f32,
    glows: bool,
    named: bool,
}

impl PieChart {
    /// `label` says what the chart shows, for assistive technology. Values
    /// below 0 count as 0.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        slices: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            label: label.into(),
            slices: slices
                .into_iter()
                .map(|(name, value)| {
                    let value = if value.is_finite() {
                        value.max(0.0)
                    } else {
                        0.0
                    };
                    (name.into(), value)
                })
                .collect(),
            size: 180.0,
            thickness: 32.0,
            center: None,
            gap: 2.0,
            glows: false,
            named: false,
        }
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The width of the ring. Half the size makes it a full pie.
    #[must_use]
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// A figure in the middle, such as the total, and what it is.
    #[must_use]
    pub fn center(mut self, value: impl Into<String>, caption: impl Into<String>) -> Self {
        self.center = Some((value.into(), caption.into()));
        self
    }

    /// The space between slices. Defaults to 2.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Each slice shines in its own color.
    #[must_use]
    pub const fn glows(mut self) -> Self {
        self.glows = true;
        self
    }

    /// Writes the names beside the slices instead of below the ring.
    #[must_use]
    pub const fn named(mut self) -> Self {
        self.named = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let total: f32 = self.slices.iter().map(|(_, value)| value).sum();
        let total = if total > 0.0 { total } else { 1.0 };
        let shares: Rc<[(f32, Color)]> = self
            .slices
            .iter()
            .enumerate()
            .map(|(index, (_, value))| (value / total, color(theme, index)))
            .collect();
        let (size, thickness) = (self.size, self.thickness.min(self.size / 2.0));
        let (space, glows) = (self.gap, self.glows);
        let ring = glide(0.0, 1.0, Duration::from_millis(700), move |grown| {
            let ring = Ring {
                shares: shares.clone(),
                thickness,
                gap: space,
                grown,
            };
            let area = Size::new(size, size);
            let ring = Rc::new(ring);
            let sharp = drawing(area, ring.clone(), |ring, canvas, size| {
                draw(ring, canvas, size);
            });
            if !glows {
                return sharp;
            }
            let light = drawing(area, ring, |ring, canvas, size| draw(ring, canvas, size));
            let light = Opacity::new(0.7, ImageFiltered::blur(9.0, light));
            Stack::new([light.into(), sharp]).into()
        });
        let mut layers = vec![ring];
        layers.extend(self.center.as_ref().map(|(value, caption)| {
            Column::new([
                Text::new(value.clone()).style(Theme::title(theme.foreground).font_size(24.0)),
                Text::new(caption.clone()).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .into()
        }));
        let entries = self.slices.iter().map(|(name, value)| {
            let percent = (value / total * 100.0).round();
            (name.clone(), format!("{} ({percent}%)", number(*value)))
        });
        let entries: Vec<(String, String)> = entries.collect();
        let spoken: Vec<String> = entries
            .iter()
            .map(|(name, value)| format!("{name} {value}"))
            .collect();
        let ring = Stack::new(layers).alignment(Alignment::CENTER);
        let chart = if self.named {
            self.names(theme, total, ring.into())
        } else {
            let entries = entries.into_iter().map(|(name, value)| (name, Some(value)));
            Column::new([ring.into(), legend(theme, entries)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        };
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken.join("; "))
            .into()
    }
}

impl PieChart {
    /// `ring` with a name beside the middle of each slice.
    fn names(&self, theme: &Theme, total: f32, ring: Widget) -> Widget {
        const NAME: Size = Size {
            width: 92.0,
            height: 42.0,
        };
        let size = Size::new(
            NAME.width.mul_add(2.0, self.size),
            NAME.height.mul_add(2.0, self.size),
        );
        let middle = center(size);
        let mut layers: Vec<Widget> = vec![Center::new(ring).into()];
        let mut before = 0.0;
        for (name, value) in self.slices.iter().filter(|(_, value)| *value > 0.0) {
            let share = value / total;
            let angle = (share / 2.0 + before).mul_add(TAU, -FRAC_PI_2);
            before += share;
            let (sin, cos) = angle.sin_cos();
            let out = self.size / 2.0 + 10.0;
            // The name touches the ring with the side that faces it.
            let left = ((cos - 1.0) / 2.0).mul_add(NAME.width, cos.mul_add(out, middle.x));
            let top = ((sin - 1.0) / 2.0).mul_add(NAME.height, sin.mul_add(out, middle.y));
            let percent = format!("{}%", (share * 100.0).round());
            let name = Text::new(name.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let percent = Text::new(percent).style(Theme::small(theme.muted_foreground));
            let name = Column::new([name, percent]).main_axis_size(MainAxisSize::Min);
            let name = SizedBox::new()
                .width(NAME.width)
                .height(NAME.height)
                .child(Align::new(Alignment::new(-cos, 0.0), name));
            layers.push(Positioned::new(name).left(left).top(top).into());
        }
        SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(Stack::new(layers).fit(incular::config::StackFit::Expand))
            .into()
    }
}

#[derive(PartialEq)]
struct Ring {
    shares: Rc<[(f32, Color)]>,
    thickness: f32,
    gap: f32,
    grown: f32,
}

fn draw(ring: &Ring, canvas: &mut Canvas, size: Size) {
    let radius = (size.width - ring.thickness) / 2.0;
    let slices = ring.shares.iter().filter(|(share, _)| *share > 0.0).count();
    let gap = if slices > 1 {
        ring.gap / radius.max(1.0)
    } else {
        0.0
    };
    let mut start = -FRAC_PI_2;
    for (share, color) in ring.shares.iter() {
        let sweep = share * TAU * ring.grown;
        if sweep > gap {
            let paint = Paint::new()
                .color(*color)
                .stroke()
                .stroke_width(ring.thickness);
            canvas.draw_arc(
                square(center(size), radius),
                start + gap / 2.0,
                sweep - gap,
                false,
                &paint,
            );
        }
        start += sweep;
    }
}

impl From<PieChart> for Widget {
    fn from(value: PieChart) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
