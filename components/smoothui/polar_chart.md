# Polar chart

Equal slices around a middle; the larger the value, the further one reaches.

```sh
cargo incular add smoothui/polar_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::smoothui::polar_chart::PolarChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    PolarChart::new(
        "Wind by direction, days",
        [
            ("North", 8.0),
            ("East", 14.0),
            ("South", 5.0),
            ("West", 19.0),
            ("Calm", 11.0),
        ],
    )
    .into()
}
```

## ui/smoothui/polar_chart.rs

```rust
//! Equal slices around a middle; the larger the value, the further one reaches.

use super::super::{
    drawing::{center, drawing, fade, square, stroke},
    evilcharts::chart::{Scale, color, legend, number},
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    time::Duration,
};

/// Good for a few parts of a cycle, such as days or directions.
#[derive(Clone)]
pub struct PolarChart {
    label: String,
    slices: Rc<[(String, f32)]>,
    size: f32,
}

impl PolarChart {
    /// Values below 0 are drawn as 0.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        slices: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        Self {
            label: label.into(),
            slices: slices
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
            size: 220.0,
        }
    }

    /// Its width and height. The default is 220.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let values = || self.slices.iter().map(|(_, value)| value.max(0.0));
        let scale = Scale::around(values());
        let shares: Rc<[(f32, Color)]> = values()
            .enumerate()
            .map(|(index, value)| (scale.share(value), color(theme, index)))
            .collect();
        let rings: Rc<[f32]> = scale.ticks().map(|tick| scale.share(tick)).collect();
        let (size, line) = (self.size, theme.border);
        let chart = glide(0.0, 1.0, Duration::from_millis(600), move |grown| {
            let rose = Rose {
                shares: shares.clone(),
                rings: rings.clone(),
                line,
                grown,
            };
            drawing(Size::new(size, size), rose, draw)
        });
        let entries = self
            .slices
            .iter()
            .map(|(name, value)| (name.clone(), Some(number(*value))));
        let chart = Column::new([chart, legend(theme, entries)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        let spoken: Vec<String> = self
            .slices
            .iter()
            .map(|(name, value)| format!("{name} {}", number(*value)))
            .collect();
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(spoken.join("; "))
            .into()
    }
}

#[derive(PartialEq)]
struct Rose {
    /// How far each slice reaches, from 0 to 1.
    shares: Rc<[(f32, Color)]>,
    rings: Rc<[f32]>,
    line: Color,
    grown: f32,
}

fn draw(rose: &Rose, canvas: &mut Canvas, size: Size) {
    let (middle, radius) = (center(size), size.width / 2.0 - 1.0);
    for ring in rose.rings.iter() {
        canvas.draw_oval(square(middle, radius * ring), &stroke(rose.line, 1.0));
    }
    let sweep = TAU / rose.shares.iter().map(|_| 1.0_f32).sum::<f32>().max(1.0);
    let mut start = -FRAC_PI_2;
    for (share, color) in rose.shares.iter() {
        let area = square(middle, radius * share * rose.grown);
        let fill = Paint::new().color(fade(*color, 0.75));
        canvas.draw_arc(area, start, sweep, true, &fill);
        canvas.draw_arc(area, start, sweep, true, &stroke(*color, 1.5));
        start += sweep;
    }
}

impl From<PolarChart> for Widget {
    fn from(value: PolarChart) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
