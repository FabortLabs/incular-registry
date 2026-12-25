# Box plot

Boxes that show how the values of each group are spread.

```sh
cargo incular add bklit/box_plot
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, theme

## Usage

```rust
use crate::ui::bklit::box_plot::BoxPlot;
use incular::prelude::*;

pub fn preview() -> Widget {
    let times = [
        ("Search", [12.0, 14.0, 15.0, 17.0, 18.0, 21.0, 24.0, 41.0]),
        ("Upload", [22.0, 27.0, 31.0, 33.0, 38.0, 40.0, 46.0, 52.0]),
        ("Export", [18.0, 20.0, 21.0, 23.0, 24.0, 26.0, 29.0, 31.0]),
    ];
    BoxPlot::new("Response times in milliseconds", times).into()
}
```

## ui/bklit/box_plot.rs

```rust
//! Boxes that show how the values of each group are spread.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{Scale, color, float, number},
        frame::{BAR, Detail, Frame, grid},
    },
    theme::Theme,
};
use incular::{painting::CornerRadii, prelude::*};
use std::rc::Rc;

/// Where the quarters of a set of values begin and end.
#[derive(Clone, Debug, PartialEq)]
pub struct Spread {
    /// The lowest and highest value that are not outliers.
    pub whiskers: [f32; 2],
    /// The first quartile, the median and the third quartile.
    pub quartiles: [f32; 3],
    /// Values more than one and a half boxes away from the box.
    pub outliers: Vec<f32>,
}

impl Spread {
    /// `None` without any number.
    #[must_use]
    pub fn of(values: impl IntoIterator<Item = f32>) -> Option<Self> {
        let mut values: Vec<f32> = values.into_iter().filter(|v| v.is_finite()).collect();
        values.sort_by(f32::total_cmp);
        let quartiles = [
            quantile(&values, 0.25)?,
            quantile(&values, 0.5)?,
            quantile(&values, 0.75)?,
        ];
        let reach = 1.5 * (quartiles[2] - quartiles[0]);
        let (inside, outliers): (Vec<f32>, Vec<f32>) = values
            .iter()
            .partition(|value| **value >= quartiles[0] - reach && **value <= quartiles[2] + reach);
        Some(Self {
            whiskers: [*inside.first()?, *inside.last()?],
            quartiles,
            outliers,
        })
    }
}

/// The value with `share` of the sorted values below it.
fn quantile(sorted: &[f32], share: f32) -> Option<f32> {
    let place = share * float(sorted.len().checked_sub(1)?);
    let below = (0..sorted.len()).rfind(|index| float(*index) <= place)?;
    let low = *sorted.get(below)?;
    let high = sorted.get(below + 1).copied().unwrap_or(low);
    Some((high - low).mul_add(place - float(below), low))
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a box to see its numbers.
#[derive(Clone, Debug)]
pub struct BoxPlot {
    label: String,
    names: Rc<[String]>,
    spreads: Rc<[Option<Spread>]>,
}

impl BoxPlot {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new<V: IntoIterator<Item = f32>>(
        label: impl Into<String>,
        groups: impl IntoIterator<Item = (impl Into<String>, V)>,
    ) -> Self {
        let (names, spreads): (Vec<String>, Vec<Option<Spread>>) = groups
            .into_iter()
            .map(|(name, values)| (name.into(), Spread::of(values)))
            .unzip();
        Self {
            label: label.into(),
            names: names.into(),
            spreads: spreads.into(),
        }
    }

    fn build(&self, theme: Theme) -> Frame {
        let every = self.spreads.iter().flatten().flat_map(|spread| {
            let ends = spread.whiskers.into_iter();
            ends.chain(spread.outliers.iter().copied())
        });
        let scale = Scale::fitting(every);
        let spoken = self.names.iter().zip(&*self.spreads).map(|(name, spread)| {
            let numbers = details(spread.as_ref())
                .into_iter()
                .map(|detail| format!("{} {}", detail.name, detail.value));
            format!("{name}: {}", numbers.collect::<Vec<_>>().join(", "))
        });
        let (spreads, shown) = (self.spreads.clone(), self.spreads.clone());
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: self.names.clone(),
            scale,
            legend: None,
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    spreads: spreads.clone(),
                    scale,
                    hovered,
                    mark: color(&theme, 0),
                    grid: theme.border,
                };
                filling(scene, draw)
            }),
            details: Rc::new(move |index| {
                details(shown.get(index).and_then(|spread| spread.as_ref()))
            }),
        }
    }
}

fn details(spread: Option<&Spread>) -> Vec<Detail> {
    let Some(spread) = spread else {
        return Vec::new();
    };
    let ([low, high], [first, median, third]) = (spread.whiskers, spread.quartiles);
    [
        ("Highest", high),
        ("Upper quarter", third),
        ("Median", median),
        ("Lower quarter", first),
        ("Lowest", low),
    ]
    .into_iter()
    .map(|(name, value)| Detail {
        color: None,
        name: name.into(),
        value: number(value),
    })
    .collect()
}

#[derive(PartialEq)]
struct Scene {
    spreads: Rc<[Option<Spread>]>,
    scale: Scale,
    hovered: Option<usize>,
    mark: Color,
    grid: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    grid(canvas, size, scene.scale, scene.grid);
    let band = size.width / float(scene.spreads.len().max(1));
    let half = (band * 0.5).min(1.5 * BAR) / 2.0;
    let y = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    for (index, spread) in scene.spreads.iter().enumerate() {
        let Some(spread) = spread else { continue };
        let x = (float(index) + 0.5) * band;
        let faded = scene.hovered.is_some_and(|hovered| hovered != index);
        let color = fade(scene.mark, if faded { 0.35 } else { 1.0 });
        let line = stroke(color, 1.5);
        let ([low, high], [first, median, third]) = (spread.whiskers, spread.quartiles);
        for (end, side) in [(low, first), (high, third)] {
            canvas.draw_line(Offset::new(x, y(end)), Offset::new(x, y(side)), &line);
            let cap = half / 2.0;
            canvas.draw_line(
                Offset::new(x - cap, y(end)),
                Offset::new(x + cap, y(end)),
                &line,
            );
        }
        let shape = RRect::new(
            Rect::from_origin_size(
                Offset::new(x - half, y(third)),
                Size::new(half * 2.0, (y(first) - y(third)).max(1.0)),
            ),
            CornerRadii::uniform(4.0),
        );
        canvas.draw_rrect(shape, &Paint::new().color(fade(color, 0.25)));
        canvas.draw_rrect(shape, &line);
        canvas.draw_line(
            Offset::new(x - half, y(median)),
            Offset::new(x + half, y(median)),
            &stroke(color, 2.5),
        );
        for outlier in &spread.outliers {
            canvas.draw_circle(Offset::new(x, y(*outlier)), 3.0, &line);
        }
    }
}

impl From<BoxPlot> for Widget {
    fn from(value: BoxPlot) -> Self {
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
