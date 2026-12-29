# Profit loss line

A line that is green over a level and red under it.

```sh
cargo incular add bklit/profit_loss_line
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, theme

## Usage

```rust
use crate::ui::bklit::profit_loss_line::ProfitLossLine;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("Jan", 12.0),
        ("Feb", 8.0),
        ("Mar", -4.0),
        ("Apr", -11.0),
        ("May", -3.0),
        ("Jun", 6.0),
        ("Jul", 14.0),
        ("Aug", 9.0),
        ("Sep", -2.0),
        ("Oct", 5.0),
    ];
    ProfitLossLine::new("Result of each month", months).into()
}
```

## Examples

### Another level

The price that was paid, not 0.

```rust
use crate::ui::bklit::profit_loss_line::ProfitLossLine;
use incular::prelude::*;

pub fn level() -> Widget {
    let days = [
        ("Mon", 101.0),
        ("Tue", 104.0),
        ("Wed", 98.0),
        ("Thu", 96.0),
        ("Fri", 103.0),
    ];
    let line = ProfitLossLine::new("Share price", days).level(100.0);
    SizedBox::new().height(200.0).child(line).into()
}
```

## ui/bklit/profit_loss_line.rs

```rust
//! A line that is green over a level and red under it.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{Scale, float, number},
        frame::{Detail, Frame, grid},
    },
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::{rc::Rc, sync::Arc};

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct ProfitLossLine {
    label: String,
    names: Rc<[String]>,
    values: Rc<[f32]>,
    level: f32,
}

impl ProfitLossLine {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        values: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let values = values.into_iter();
        let (names, values): (Vec<String>, Vec<f32>) = values
            .map(|(name, value)| (name.into(), if value.is_finite() { value } else { 0.0 }))
            .unzip();
        Self {
            label: label.into(),
            names: names.into(),
            values: values.into(),
            level: 0.0,
        }
    }

    /// Where profit begins, such as the price that was paid. Defaults to 0.
    #[must_use]
    pub fn level(mut self, level: f32) -> Self {
        self.level = level;
        self
    }

    fn build(&self, theme: Theme) -> Frame {
        let scale = Scale::fitting(self.values.iter().copied().chain([self.level]));
        let spoken = self.names.iter().zip(&*self.values);
        let spoken = spoken.map(|(name, value)| format!("{name}: {}", number(*value)));
        let (values, shown, level) = (self.values.clone(), self.values.clone(), self.level);
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: self.names.clone(),
            scale,
            legend: None,
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    values: values.clone(),
                    level,
                    scale,
                    hovered,
                    grid: theme.border,
                    cross: theme.muted_foreground,
                    surface: theme.background,
                };
                filling(scene, draw)
            }),
            details: Rc::new(move |index| {
                let value = shown.get(index).copied().unwrap_or_default();
                let away = value - level;
                let sign = if away > 0.0 { "+" } else { "" };
                let away = Detail {
                    color: Some(side(away)),
                    name: if away < 0.0 { "Loss" } else { "Profit" }.into(),
                    value: format!("{sign}{}", number(away)),
                };
                let value = Detail {
                    color: None,
                    name: "Value".into(),
                    value: number(value),
                };
                vec![value, away]
            }),
        }
    }
}

fn side(away: f32) -> Color {
    hex(if away < 0.0 { 0xe1_1d_48 } else { 0x05_96_69 })
}

#[derive(PartialEq)]
struct Scene {
    values: Rc<[f32]>,
    level: f32,
    scale: Scale,
    hovered: Option<usize>,
    grid: Color,
    cross: Color,
    surface: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    grid(canvas, size, scene.scale, scene.grid);
    let band = size.width / float(scene.values.len().max(1));
    let y = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    let values = scene.values.iter().enumerate();
    let points: Vec<Offset> = values
        .map(|(index, value)| Offset::new((float(index) + 0.5) * band, y(*value)))
        .collect();
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let level = y(scene.level);
    // The colour changes at once, at the level.
    let paint = |light: f32| {
        let at = level / size.height.max(1.0);
        let stops = [(0.0, 1.0), (at, 1.0), (at, -1.0), (1.0, -1.0)];
        let stops = stops.map(|(offset, away)| GradientStop {
            offset,
            color: fade(side(away), light),
        });
        let stops = GradientStops::new(stops.to_vec());
        LinearGradient::new(Offset::ZERO, Offset::new(0.0, size.height), stops)
    };
    let line = || {
        let mut line = Path::builder();
        line.move_to(*first);
        for point in &points[1..] {
            line.line_to(*point);
        }
        line
    };
    let mut area = line();
    area.line_to(Offset::new(last.x, level))
        .line_to(Offset::new(first.x, level))
        .close();
    let wash = Paint::new().brush(paint(0.18));
    canvas.draw_path(Arc::new(area.build()), &wash, FillRule::NonZero);
    let ends = [Offset::new(0.0, level), Offset::new(size.width, level)];
    canvas.draw_line(ends[0], ends[1], &stroke(scene.cross, 1.0));
    let paint = Paint::new().brush(paint(1.0)).stroke().stroke_width(2.0);
    canvas.draw_path(Arc::new(line().build()), &paint, FillRule::NonZero);
    let Some(index) = scene.hovered else { return };
    if let (Some(point), Some(value)) = (points.get(index), scene.values.get(index)) {
        let color = side(value - scene.level);
        canvas.draw_circle(*point, 6.0, &Paint::new().color(scene.surface));
        canvas.draw_circle(*point, 4.0, &Paint::new().color(color));
    }
}

impl From<ProfitLossLine> for Widget {
    fn from(value: ProfitLossLine) -> Self {
        Builder::new(move |context| value.build(Theme::of(context)).into()).into()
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
