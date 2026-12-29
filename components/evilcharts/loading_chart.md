# Loading chart

Stands where a chart will be, while its values are on the way.

```sh
cargo incular add evilcharts/loading_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/curve, motion, theme

## Usage

```rust
use crate::ui::evilcharts::loading_chart::{LoadingChart, LoadingMarks};
use incular::prelude::*;

pub fn preview() -> Widget {
    LoadingChart::new(LoadingMarks::Bars).into()
}
```

## Examples

### Line

```rust
use crate::ui::evilcharts::loading_chart::{LoadingChart, LoadingMarks};
use incular::prelude::*;

pub fn line() -> Widget {
    LoadingChart::new(LoadingMarks::Line)
        .text("Fetching prices")
        .into()
}
```

### Ring

```rust
use crate::ui::evilcharts::loading_chart::{LoadingChart, LoadingMarks};
use incular::prelude::*;

pub fn ring() -> Widget {
    LoadingChart::new(LoadingMarks::Ring).into()
}
```

## ui/evilcharts/loading_chart.rs

```rust
//! Stands where a chart will be, while its values are on the way.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        motion::Looping,
        theme::Theme,
    },
    chart::{HEIGHT, float},
    curve::{Curve, trace},
};
use incular::{painting::CornerRadii, prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

/// What the chart will be made of.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LoadingMarks {
    #[default]
    Bars,
    Line,
    Ring,
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct LoadingChart {
    marks: LoadingMarks,
    text: String,
}

impl LoadingChart {
    #[must_use]
    pub fn new(marks: LoadingMarks) -> Self {
        Self {
            marks,
            text: "Loading".into(),
        }
    }

    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    fn build(&self, theme: Theme) -> Widget {
        let marks = self.marks;
        let picture = Looping::new(Duration::from_millis(2400), move |phase| {
            let ghost = Ghost {
                marks,
                phase,
                ink: theme.muted_foreground,
                line: theme.border,
            };
            filling(ghost, draw)
        });
        let text = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 6.0))
            .decoration(theme.popover_decoration())
            .child(Text::new(self.text.clone()).style(Theme::label(theme.popover_foreground)));
        let chart = Stack::new([
            Widget::from(picture),
            ExcludeSemantics::new(Center::new(text)).into(),
        ])
        .fit(incular::config::StackFit::Expand);
        let chart = Semantics::new(chart)
            .role(SemanticRole::Status)
            .label(self.text.clone())
            .live_region(true);
        LimitedBox::new(chart).max_height(HEIGHT).into()
    }
}

#[derive(PartialEq)]
struct Ghost {
    marks: LoadingMarks,
    phase: f32,
    ink: Color,
    line: Color,
}

impl Ghost {
    /// How strong it is at `share` of the way: a light runs across.
    fn strength(&self, share: f32) -> f32 {
        let away = (share - self.phase).rem_euclid(1.0);
        0.35_f32.mul_add((away * TAU).cos().max(0.0), 0.12)
    }
}

/// How high a ghost is, from 0 to 1. It rises and falls with time.
fn height(place: usize, phase: f32) -> f32 {
    let wave = float(place).mul_add(0.9, phase * TAU).sin();
    let still = float(place).mul_add(2.3, 1.0).sin();
    0.12_f32.mul_add(wave, 0.22_f32.mul_add(still, 0.55))
}

fn draw(ghost: &Ghost, canvas: &mut Canvas, size: Size) {
    const COUNT: usize = 12;
    if ghost.marks == LoadingMarks::Ring {
        let radius = size.width.min(size.height).mul_add(0.5, -14.0).max(8.0);
        let area = super::super::drawing::square(super::super::drawing::center(size), radius);
        for piece in 0..COUNT {
            let share = float(piece) / float(COUNT);
            let paint = Paint::new()
                .color(fade(ghost.ink, ghost.strength(share)))
                .stroke()
                .stroke_width(22.0);
            canvas.draw_arc(area, share * TAU, TAU / float(COUNT) - 0.03, false, &paint);
        }
        return;
    }
    for line in 0..5 {
        let y = float(line) / 4.0 * size.height;
        let paint = stroke(ghost.line, 1.0);
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &paint);
    }
    let band = size.width / float(COUNT);
    if ghost.marks == LoadingMarks::Bars {
        for place in 0..COUNT {
            let tall = height(place, ghost.phase) * size.height;
            let bar = Rect::from_origin_size(
                Offset::new(float(place).mul_add(band, band * 0.2), size.height - tall),
                Size::new(band * 0.6, tall),
            );
            let color = fade(ghost.ink, ghost.strength(float(place) / float(COUNT)));
            let bar = RRect::new(bar, CornerRadii::uniform(4.0));
            canvas.draw_rrect(bar, &Paint::new().color(color));
        }
        return;
    }
    let points = (0..=COUNT).map(|place| {
        let y = (1.0 - height(place, ghost.phase)) * size.height;
        Offset::new(float(place) * band, y)
    });
    let points: Vec<Offset> = points.collect();
    let path = Arc::new(trace(&points, Curve::Monotone).build());
    let line = stroke(fade(ghost.ink, 0.5), 2.0);
    canvas.draw_path(path, &line, FillRule::NonZero);
}

impl From<LoadingChart> for Widget {
    fn from(value: LoadingChart) -> Self {
        Builder::new(move |context| value.build(Theme::of(context))).into()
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
