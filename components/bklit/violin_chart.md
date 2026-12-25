# Violin chart

Shapes as wide as many values are, for each group.

```sh
cargo incular add bklit/violin_chart
```

- Works with incular 0.1.6
- Also adds: bklit/box_plot, drawing, evilcharts/chart, evilcharts/frame, theme

## Usage

```rust
use crate::ui::bklit::violin_chart::ViolinChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let times = [
        (
            "Search",
            vec![12.0, 14.0, 15.0, 15.0, 16.0, 17.0, 18.0, 21.0, 24.0, 31.0],
        ),
        (
            "Upload",
            vec![18.0, 20.0, 21.0, 22.0, 24.0, 38.0, 40.0, 41.0, 42.0, 46.0],
        ),
        (
            "Export",
            vec![18.0, 23.0, 26.0, 28.0, 29.0, 30.0, 31.0, 33.0, 36.0, 44.0],
        ),
    ];
    ViolinChart::new("Response times in milliseconds", times).into()
}
```

## ui/bklit/violin_chart.rs

```rust
//! Shapes as wide as many values are, for each group.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        evilcharts::{
            chart::{Scale, color, float, number},
            frame::{Detail, Frame, grid},
        },
        theme::Theme,
    },
    box_plot::Spread,
};
use incular::prelude::*;
use std::{rc::Rc, sync::Arc};

/// How many heights the width of a shape is worked out for.
const STEPS: u8 = 40;

/// The values of one group.
#[derive(Clone, Debug, PartialEq)]
struct Violin {
    spread: Spread,
    /// Values from low to high, each with the share of the widest place.
    outline: Vec<(f32, f32)>,
}

impl Violin {
    fn of(values: impl IntoIterator<Item = f32>) -> Option<Self> {
        let values: Vec<f32> = values.into_iter().filter(|v| v.is_finite()).collect();
        let spread = Spread::of(values.iter().copied())?;
        let low = values.iter().copied().fold(f32::INFINITY, f32::min);
        let high = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        // Silverman's rule: smooth enough to see the shape, no smoother.
        let count = float(values.len());
        let mean = values.iter().sum::<f32>() / count;
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f32>()
            / count;
        let smooth = (0.9 * variance.sqrt() * count.powf(-0.2)).max(f32::MIN_POSITIVE);
        let near = |at: f32| -> f32 {
            let bells = values.iter().map(|value| {
                let away = (at - value) / smooth;
                (away * away / -2.0).exp()
            });
            bells.sum()
        };
        let outline: Vec<(f32, f32)> = (0..=STEPS)
            .map(|step| f32::from(step) / f32::from(STEPS))
            .map(|part| (high - low).mul_add(part, low))
            .map(|at| (at, near(at)))
            .collect();
        let widest = outline.iter().map(|(_, near)| *near).fold(0.0, f32::max);
        let outline = outline.into_iter().map(|(at, near)| (at, near / widest));
        Some(Self {
            spread,
            outline: outline.collect(),
        })
    }
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a shape to see its numbers.
#[derive(Clone, Debug)]
pub struct ViolinChart {
    label: String,
    names: Rc<[String]>,
    violins: Rc<[Option<Violin>]>,
}

impl ViolinChart {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new<V: IntoIterator<Item = f32>>(
        label: impl Into<String>,
        groups: impl IntoIterator<Item = (impl Into<String>, V)>,
    ) -> Self {
        let groups = groups.into_iter();
        let (names, violins): (Vec<String>, Vec<Option<Violin>>) = groups
            .map(|(name, values)| (name.into(), Violin::of(values)))
            .unzip();
        Self {
            label: label.into(),
            names: names.into(),
            violins: violins.into(),
        }
    }

    fn build(&self, theme: Theme) -> Frame {
        let all = self.violins.iter().flatten();
        let scale = Scale::fitting(all.flat_map(|violin| violin.outline.iter().map(|(at, _)| *at)));
        let spoken = self.names.iter().zip(&*self.violins).map(|(name, violin)| {
            let details = details(violin.as_ref()).into_iter();
            let numbers = details.map(|detail| format!("{} {}", detail.name, detail.value));
            format!("{name}: {}", numbers.collect::<Vec<_>>().join(", "))
        });
        let (violins, shown) = (self.violins.clone(), self.violins.clone());
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: self.names.clone(),
            scale,
            legend: None,
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    violins: violins.clone(),
                    scale,
                    hovered,
                    mark: color(&theme, 0),
                    grid: theme.border,
                    surface: theme.background,
                };
                filling(scene, draw)
            }),
            details: Rc::new(move |index| {
                details(shown.get(index).and_then(|violin| violin.as_ref()))
            }),
        }
    }
}

fn details(violin: Option<&Violin>) -> Vec<Detail> {
    let Some(violin) = violin else {
        return Vec::new();
    };
    let [first, median, third] = violin.spread.quartiles;
    let details = [
        ("Upper quarter", third),
        ("Median", median),
        ("Lower quarter", first),
    ];
    let details = details.map(|(name, value)| Detail {
        color: None,
        name: name.into(),
        value: number(value),
    });
    details.into()
}

#[derive(PartialEq)]
struct Scene {
    violins: Rc<[Option<Violin>]>,
    scale: Scale,
    hovered: Option<usize>,
    mark: Color,
    grid: Color,
    surface: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    grid(canvas, size, scene.scale, scene.grid);
    let band = size.width / float(scene.violins.len().max(1));
    let half = (band * 0.35).min(48.0);
    let y = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    for (index, violin) in scene.violins.iter().enumerate() {
        let Some(violin) = violin else { continue };
        let x = (float(index) + 0.5) * band;
        let faded = scene.hovered.is_some_and(|hovered| hovered != index);
        let color = fade(scene.mark, if faded { 0.35 } else { 1.0 });
        let right = violin.outline.iter();
        let right = right.map(|(at, wide)| Offset::new(wide.mul_add(half, x), y(*at)));
        let left = violin.outline.iter().rev();
        let left = left.map(|(at, wide)| Offset::new(wide.mul_add(-half, x), y(*at)));
        let mut shape = Path::builder();
        for (place, point) in right.chain(left).enumerate() {
            if place == 0 {
                shape.move_to(point);
            } else {
                shape.line_to(point);
            }
        }
        shape.close();
        let shape = Arc::new(shape.build());
        let wash = Paint::new().color(fade(color, 0.25));
        canvas.draw_path(shape.clone(), &wash, FillRule::NonZero);
        canvas.draw_path(shape, &stroke(color, 1.5), FillRule::NonZero);
        let [first, median, third] = violin.spread.quartiles;
        let [low, high] = [first, third].map(|value| Offset::new(x, y(value)));
        canvas.draw_line(low, high, &stroke(color, 5.0));
        let median = Offset::new(x, y(median));
        canvas.draw_circle(median, 4.0, &Paint::new().color(scene.surface));
        canvas.draw_circle(median, 4.0, &stroke(color, 2.0));
    }
}

impl From<ViolinChart> for Widget {
    fn from(value: ViolinChart) -> Self {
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
