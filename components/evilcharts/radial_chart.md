# Radial chart

Bars bent into rings, for a few shares side by side.

```sh
cargo incular add evilcharts/radial_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::evilcharts::radial_chart::RadialChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let goals = [("Move", 82.0), ("Exercise", 64.0), ("Stand", 91.0)];
    RadialChart::new("Goals reached today, in percent", 100.0, goals).into()
}
```

## Examples

### Half

```rust
use crate::ui::evilcharts::radial_chart::RadialChart;
use incular::prelude::*;

pub fn half() -> Widget {
    let done = [("Written", 82.0), ("Checked", 64.0)];
    RadialChart::new("Chapters done, in percent", 100.0, done)
        .half(true)
        .into()
}
```

## ui/evilcharts/radial_chart.rs

```rust
//! Bars bent into rings, for a few shares side by side.

use super::{
    super::{
        drawing::{center, drawing, square, stroke},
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

/// Rings further out are longer for the same value, so the legend gives the
/// numbers.
#[derive(Clone, Debug)]
pub struct RadialChart {
    label: String,
    bars: Rc<[(String, f32)]>,
    max: f32,
    size: f32,
    thickness: f32,
    half: bool,
}

impl RadialChart {
    /// `label` says what the chart shows, for assistive technology. Every
    /// value is drawn as its share of `max`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        max: f32,
        bars: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            label: label.into(),
            bars: bars
                .into_iter()
                .map(|(name, value)| {
                    let value = if value.is_finite() { value } else { 0.0 };
                    (name.into(), value)
                })
                .collect(),
            max: if max > 0.0 { max } else { 1.0 },
            size: 180.0,
            thickness: 14.0,
            half: false,
        }
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The width of each ring.
    #[must_use]
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Draws the upper half only.
    #[must_use]
    pub fn half(mut self, half: bool) -> Self {
        self.half = half;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let shares: Rc<[(f32, Color)]> = self
            .bars
            .iter()
            .enumerate()
            .map(|(index, (_, value))| {
                let share = (value / self.max).clamp(0.0, 1.0);
                (share, color(theme, index))
            })
            .collect();
        let (size, thickness, half) = (self.size, self.thickness, self.half);
        let track = theme.muted;
        let rings = glide(0.0, 1.0, Duration::from_millis(700), move |grown| {
            let rings = Rings {
                shares: shares.clone(),
                thickness,
                grown,
                half,
                track,
            };
            let height = if half {
                f32::midpoint(size, thickness)
            } else {
                size
            };
            drawing(Size::new(size, height), rings, draw)
        });
        let entries = self
            .bars
            .iter()
            .map(|(name, value)| (name.clone(), Some(number(*value))));
        let chart = Column::new([rings, legend(theme, entries)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        let spoken: Vec<String> = self
            .bars
            .iter()
            .map(|(name, value)| format!("{name} {} of {}", number(*value), number(self.max)))
            .collect();
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken.join("; "))
            .into()
    }
}

#[derive(PartialEq)]
struct Rings {
    shares: Rc<[(f32, Color)]>,
    thickness: f32,
    grown: f32,
    half: bool,
    track: Color,
}

fn draw(rings: &Rings, canvas: &mut Canvas, size: Size) {
    const GAP: f32 = 4.0;
    let middle = center(Size::new(size.width, size.width));
    let (start, turn) = if rings.half {
        (-2.0 * FRAC_PI_2, TAU / 2.0)
    } else {
        (-FRAC_PI_2, TAU)
    };
    for ((share, color), index) in rings.shares.iter().zip(0_u16..) {
        let radius = f32::from(index).mul_add(
            -(rings.thickness + GAP),
            (size.width - rings.thickness) / 2.0,
        );
        if radius < rings.thickness / 2.0 {
            break;
        }
        let mut arc = |share: f32, color: Color| {
            let paint = stroke(color, rings.thickness);
            canvas.draw_arc(square(middle, radius), start, turn * share, false, &paint);
        };
        arc(1.0, rings.track);
        if *share > 0.0 {
            arc(share * rings.grown, *color);
        }
    }
}

impl From<RadialChart> for Widget {
    fn from(value: RadialChart) -> Self {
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
