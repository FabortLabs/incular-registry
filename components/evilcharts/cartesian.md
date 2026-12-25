# Cartesian

The marks of the bar, line and area charts.

```sh
cargo incular add evilcharts/cartesian
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, motion, theme

## ui/evilcharts/cartesian.rs

```rust
//! The marks of the bar, line and area charts.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        motion::glide,
        theme::Theme,
    },
    chart::{Scale, Series, color, description, legend, number},
    frame::{BAR, Detail, Frame, GAP, bar, grid},
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// How the values are drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    /// Bars side by side.
    Bar,
    /// Bars on top of each other. Values below 0 count as 0.
    StackedBar,
    Line,
    Area,
}

/// What the bar, line and area charts show. As large as its parent allows. In
/// a page that scrolls it is 240 high unless you say otherwise.
#[derive(Clone, Debug)]
pub struct Cartesian {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    mark: Mark,
    smooth: bool,
}

impl Cartesian {
    #[must_use]
    pub fn new(
        mark: Mark,
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            mark,
            smooth: false,
        }
    }

    #[must_use]
    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    fn scale(&self) -> Scale {
        if self.mark == Mark::StackedBar {
            let sum = |index| -> f32 {
                self.series
                    .iter()
                    .map(|series| series.at(index).max(0.0))
                    .sum()
            };
            Scale::around((0..self.categories.len()).map(sum))
        } else {
            Scale::around(
                self.series
                    .iter()
                    .flat_map(|series| series.values.iter().copied()),
            )
        }
    }

    fn build(&self, theme: Theme) -> Frame {
        let scale = self.scale();
        // One series is named by the title of the chart.
        let legend = (self.series.len() > 1).then(|| {
            let names = self.series.iter().map(|series| (series.name.clone(), None));
            legend(&theme, names)
        });
        let (chart, series) = (self.clone(), self.series.clone());
        Frame {
            label: self.label.clone(),
            spoken: description(&self.categories, &self.series),
            categories: self.categories.clone(),
            scale,
            legend,
            marks: Rc::new(move |hovered| chart.marks(theme, scale, hovered)),
            details: Rc::new(move |index| {
                let details = series.iter().enumerate().map(|(place, series)| Detail {
                    color: Some(color(&theme, place)),
                    name: series.name.clone(),
                    value: number(series.at(index)),
                });
                details.collect()
            }),
        }
    }

    fn marks(&self, theme: Theme, scale: Scale, hovered: Option<usize>) -> Widget {
        let (series, mark, smooth) = (self.series.clone(), self.mark, self.smooth);
        let count = self.categories.len();
        let colors: Rc<[Color]> = (0..series.len())
            .map(|index| color(&theme, index))
            .collect();
        glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
            let scene = Scene {
                series: series.clone(),
                colors: colors.clone(),
                count,
                scale,
                mark,
                smooth,
                hovered,
                grown,
                grid: theme.border,
                surface: theme.background,
                accent: theme.accent,
                cross: theme.input,
            };
            filling(scene, draw)
        })
    }
}

#[derive(PartialEq)]
struct Scene {
    series: Rc<[Series]>,
    colors: Rc<[Color]>,
    count: usize,
    scale: Scale,
    mark: Mark,
    smooth: bool,
    hovered: Option<usize>,
    /// How far the marks have grown, from 0 to 1.
    grown: f32,
    grid: Color,
    surface: Color,
    accent: Color,
    cross: Color,
}

impl Scene {
    fn band(&self, size: Size) -> f32 {
        size.width / f32::from(u16::try_from(self.count).unwrap_or(u16::MAX).max(1))
    }

    fn y(&self, value: f32, size: Size) -> f32 {
        (1.0 - self.scale.share(value * self.grown)) * size.height
    }
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    let hovered = scene
        .hovered
        .map(|index| f32::from(u16::try_from(index).unwrap_or(u16::MAX)) * band);
    let bars = matches!(scene.mark, Mark::Bar | Mark::StackedBar);
    if let Some(x) = hovered
        && bars
    {
        let wash = Rect::from_origin_size(Offset::new(x, 0.0), Size::new(band, size.height));
        canvas.draw_rect(wash, &Paint::new().color(scene.accent));
    }
    grid(canvas, size, scene.scale, scene.grid);
    if let Some(x) = hovered
        && !bars
    {
        let x = x + band / 2.0;
        let line = stroke(scene.cross, 1.0);
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &line);
    }
    match scene.mark {
        Mark::Bar => side_by_side(scene, canvas, size),
        Mark::StackedBar => stacked(scene, canvas, size),
        Mark::Line | Mark::Area => lines(scene, canvas, size),
    }
}

fn side_by_side(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    let series = f32::from(u16::try_from(scene.series.len()).unwrap_or(u16::MAX).max(1));
    let width = (band * 0.8 / series - GAP).clamp(1.0, BAR);
    let group = series.mul_add(width + GAP, -GAP);
    let base = scene.y(0.0, size);
    for (index, category) in (0..scene.count).zip(0_u16..) {
        let start = (f32::from(category) + 0.5).mul_add(band, -group / 2.0);
        for ((series, color), place) in scene.series.iter().zip(&*scene.colors).zip(0_u16..) {
            let x = f32::from(place).mul_add(width + GAP, start);
            let end = scene.y(series.at(index), size);
            bar(canvas, x, width, [base, end], true, *color);
        }
    }
}

fn stacked(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    let width = (band * 0.6).clamp(1.0, BAR);
    for (index, category) in (0..scene.count).zip(0_u16..) {
        let x = (f32::from(category) + 0.5).mul_add(band, -width / 2.0);
        let top = scene
            .series
            .iter()
            .rposition(|series| series.at(index) > 0.0);
        let mut sum = 0.0;
        for (place, (series, color)) in scene.series.iter().zip(&*scene.colors).enumerate() {
            let value = series.at(index).max(0.0);
            if value <= 0.0 {
                continue;
            }
            // The gap is taken from the bottom of what is on top.
            let gap = if sum > 0.0 { GAP } else { 0.0 };
            let base = scene.y(sum, size) - gap;
            sum += value;
            let end = scene.y(sum, size);
            if end < base {
                bar(canvas, x, width, [base, end], top == Some(place), *color);
            }
        }
    }
}

fn lines(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    let base = scene.y(0.0, size);
    let points: Vec<Vec<Offset>> = scene
        .series
        .iter()
        .map(|series| {
            (0..scene.count)
                .zip(0_u16..)
                .map(|(index, place)| {
                    let x = (f32::from(place) + 0.5) * band;
                    Offset::new(x, scene.y(series.at(index), size))
                })
                .collect()
        })
        .collect();
    if scene.mark == Mark::Area {
        for (points, color) in points.iter().zip(&*scene.colors) {
            let (Some(first), Some(last)) = (points.first(), points.last()) else {
                continue;
            };
            let mut outline = trace(points, scene.smooth);
            outline
                .line_to(Offset::new(last.x, base))
                .line_to(Offset::new(first.x, base))
                .close();
            let stop = |offset, opacity| GradientStop {
                offset,
                color: fade(*color, opacity),
            };
            let wash = LinearGradient::new(
                Offset::ZERO,
                Offset::new(0.0, size.height),
                GradientStops::new(vec![stop(0.0, 0.25), stop(1.0, 0.02)]),
            );
            let path = Arc::new(outline.build());
            canvas.draw_path(path, &Paint::new().brush(wash), FillRule::NonZero);
        }
    }
    for (points, color) in points.iter().zip(&*scene.colors) {
        let path = Arc::new(trace(points, scene.smooth).build());
        canvas.draw_path(path, &stroke(*color, 2.0), FillRule::NonZero);
    }
    let Some(index) = scene.hovered else {
        return;
    };
    for (points, color) in points.iter().zip(&*scene.colors) {
        if let Some(point) = points.get(index) {
            // The ring keeps dots apart where lines meet.
            canvas.draw_circle(*point, 6.0, &Paint::new().color(scene.surface));
            canvas.draw_circle(*point, 4.0, &Paint::new().color(*color));
        }
    }
}

/// A line through `points`. A smooth one is level at each of them, so it
/// never goes past a value.
fn trace(points: &[Offset], smooth: bool) -> incular::painting::PathBuilder {
    let mut path = Path::builder();
    if let Some(first) = points.first() {
        path.move_to(*first);
    }
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        if smooth {
            let middle = f32::midpoint(from.x, to.x);
            path.cubic_to(Offset::new(middle, from.y), Offset::new(middle, to.y), *to);
        } else {
            path.line_to(*to);
        }
    }
    path
}

impl From<Cartesian> for Widget {
    fn from(value: Cartesian) -> Self {
        Builder::new(move |context| value.build(Theme::of(context)).into()).into()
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
