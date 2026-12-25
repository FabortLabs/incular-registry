# Waterfall chart

How a total comes about, step by step.

```sh
cargo incular add bklit/waterfall_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, theme

## Usage

```rust
use crate::ui::bklit::waterfall_chart::{Step, WaterfallChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let steps = [
        ("Sales", Step::Change(420.0)),
        ("Services", Step::Change(180.0)),
        ("Income", Step::Total),
        ("Salaries", Step::Change(-290.0)),
        ("Rent", Step::Change(-85.0)),
        ("Profit", Step::Total),
    ];
    WaterfallChart::new("Where the profit comes from", steps).into()
}
```

## ui/bklit/waterfall_chart.rs

```rust
//! How a total comes about, step by step.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{Scale, color, float, number, swatch},
        frame::{BAR, Detail, Frame, GAP, bar, grid},
    },
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Adds to the sum so far, or takes from it when negative.
    Change(f32),
    /// Shows the sum so far, all the way from 0.
    Total,
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a bar to see its numbers.
#[derive(Clone, Debug)]
pub struct WaterfallChart {
    label: String,
    names: Rc<[String]>,
    bars: Rc<[Bar]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    from: f32,
    to: f32,
    total: bool,
}

impl Bar {
    /// Which colour it has: up, down or total.
    fn kind(&self) -> usize {
        if self.total {
            2
        } else {
            usize::from(self.to < self.from)
        }
    }
}

impl WaterfallChart {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        steps: impl IntoIterator<Item = (impl Into<String>, Step)>,
    ) -> Self {
        let mut sum = 0.0;
        let (names, bars): (Vec<String>, Vec<Bar>) = steps
            .into_iter()
            .map(|(name, step)| {
                let bar = match step {
                    Step::Change(change) => Bar {
                        from: sum,
                        to: sum + if change.is_finite() { change } else { 0.0 },
                        total: false,
                    },
                    Step::Total => Bar {
                        from: 0.0,
                        to: sum,
                        total: true,
                    },
                };
                sum = bar.to;
                (name.into(), bar)
            })
            .unzip();
        Self {
            label: label.into(),
            names: names.into(),
            bars: bars.into(),
        }
    }

    fn build(&self, theme: Theme) -> Frame {
        let colors = [color(&theme, 0), color(&theme, 1), theme.muted_foreground];
        let scale = Scale::around(self.bars.iter().map(|bar| bar.to));
        let spoken = self.names.iter().zip(&*self.bars).map(|(name, bar)| {
            let details = details(bar, &colors);
            let numbers: Vec<String> = details
                .iter()
                .map(|detail| format!("{} {}", detail.name, detail.value))
                .collect();
            format!("{name}: {}", numbers.join(", "))
        });
        let kinds = ["Increase", "Decrease", "Total"].into_iter().zip(colors);
        let legend = Wrap::new(kinds.map(|(name, color)| {
            Row::new([
                swatch(color),
                Text::new(name)
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
        }))
        .spacing(16.0);
        let (bars, shown) = (self.bars.clone(), self.bars.clone());
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: self.names.clone(),
            scale,
            legend: Some(legend.into()),
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    bars: bars.clone(),
                    scale,
                    hovered,
                    colors,
                    grid: theme.border,
                    link: theme.input,
                };
                filling(scene, draw)
            }),
            details: Rc::new(move |index| {
                shown
                    .get(index)
                    .map_or_else(Vec::new, |bar| details(bar, &colors))
            }),
        }
    }
}

fn details(bar: &Bar, colors: &[Color; 3]) -> Vec<Detail> {
    let sum = Detail {
        color: bar.total.then_some(colors[2]),
        name: "Total".into(),
        value: number(bar.to),
    };
    if bar.total {
        return vec![sum];
    }
    let change = bar.to - bar.from;
    let sign = if change > 0.0 { "+" } else { "" };
    let change = Detail {
        color: Some(colors[bar.kind()]),
        name: "Change".into(),
        value: format!("{sign}{}", number(change)),
    };
    vec![change, sum]
}

#[derive(PartialEq)]
struct Scene {
    bars: Rc<[Bar]>,
    scale: Scale,
    hovered: Option<usize>,
    colors: [Color; 3],
    grid: Color,
    link: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    grid(canvas, size, scene.scale, scene.grid);
    let band = size.width / float(scene.bars.len().max(1));
    let width = (band * 0.6).clamp(1.0, 1.5 * BAR);
    let y = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    for (index, step) in scene.bars.iter().enumerate() {
        let x = (float(index) + 0.5).mul_add(band, -width / 2.0);
        // A line leads from the end of one bar to the start of the next.
        if index + 1 < scene.bars.len() {
            canvas.draw_line(
                Offset::new(x + width + GAP, y(step.to)),
                Offset::new(x + band - GAP, y(step.to)),
                &stroke(scene.link, 1.0),
            );
        }
        let faded = scene.hovered.is_some_and(|hovered| hovered != index);
        let color = fade(scene.colors[step.kind()], if faded { 0.35 } else { 1.0 });
        bar(canvas, x, width, [y(step.from), y(step.to)], true, color);
    }
}

impl From<WaterfallChart> for Widget {
    fn from(value: WaterfallChart) -> Self {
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
