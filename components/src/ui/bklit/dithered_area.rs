//! An area shaded with dots of one colour, as on old screens.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{Scale, Series, color, description, float, legend, number},
        curve::{Curve, sampled, trace},
        frame::{Detail, Frame, grid},
    },
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc};

/// Where the dots are close together.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Ramp {
    /// At the line, and fewer below it.
    #[default]
    Down,
    /// At the bottom.
    Up,
    /// As many everywhere.
    Even,
}

/// Areas of several series lie over each other, so give the highest one
/// first.
#[derive(Clone, Debug)]
pub struct DitheredArea {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    ramp: Ramp,
    dot: f32,
}

impl DitheredArea {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            ramp: Ramp::Down,
            dot: 3.0,
        }
    }

    #[must_use]
    pub const fn ramp(mut self, ramp: Ramp) -> Self {
        self.ramp = ramp;
        self
    }

    /// How large a dot is. Defaults to 3.
    #[must_use]
    pub const fn dot(mut self, dot: f32) -> Self {
        self.dot = dot.max(1.5);
        self
    }

    fn build(&self, theme: Theme) -> Frame {
        let count = self.categories.len();
        let values = self.series.iter();
        let values = values.flat_map(|series| (0..count).map(|at| series.at(at)));
        let scale = Scale::around(values);
        let names = self.series.iter().map(|series| (series.name.clone(), None));
        let (own, told) = (self.clone(), Rc::clone(&self.series));
        Frame {
            label: self.label.clone(),
            spoken: description(&self.categories, &self.series),
            categories: Rc::clone(&self.categories),
            scale,
            legend: (self.series.len() > 1).then(|| legend(&theme, names)),
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    count,
                    series: Rc::clone(&own.series),
                    ramp: own.ramp,
                    dot: own.dot,
                    scale,
                    hovered,
                    theme,
                };
                filling(scene, draw)
            }),
            details: Rc::new(move |index| {
                let series = told.iter().enumerate();
                let detail = series.map(|(place, series)| Detail {
                    color: Some(color(&theme, place)),
                    name: series.name.clone(),
                    value: number(series.at(index)),
                });
                detail.collect()
            }),
        }
    }
}

#[derive(PartialEq)]
struct Scene {
    count: usize,
    series: Rc<[Series]>,
    ramp: Ramp,
    dot: f32,
    scale: Scale,
    hovered: Option<usize>,
    theme: Theme,
}

/// How dense an area must be for the dot in this row and column to show. Dots
/// that show one after the other are far apart: this is an ordered dither with
/// a Bayer matrix.
#[must_use]
pub fn threshold(row: usize, column: usize) -> f32 {
    const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (f32::from(ORDER[row % 4][column % 4]) + 0.5) / 16.0
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let theme = &scene.theme;
    grid(canvas, size, scene.scale, theme.border);
    let band = size.width / float(scene.count.max(1));
    let level = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    let base = level(0.0);
    for (place, series) in scene.series.iter().enumerate() {
        let points =
            (0..scene.count).map(|at| Offset::new((float(at) + 0.5) * band, level(series.at(at))));
        let points: Vec<Offset> = points.collect();
        let line = sampled(&points, Curve::Monotone);
        let own = color(theme, place);
        let mut dots = Path::builder();
        let mut from = 0;
        for column in 0.. {
            let x = (float(column) + 0.5) * scene.dot;
            if x > size.width {
                break;
            }
            // The part of the line over this column.
            while line.get(from + 1).is_some_and(|next| next.x < x) {
                from += 1;
            }
            let (Some(left), Some(right)) = (line.get(from), line.get(from + 1)) else {
                break;
            };
            if left.x > x {
                continue;
            }
            let share = (x - left.x) / (right.x - left.x).max(f32::MIN_POSITIVE);
            let top = (right.y - left.y).mul_add(share, left.y);
            let (over, under) = (top.min(base), top.max(base));
            for row in 0.. {
                let y = (float(row) + 0.5) * scene.dot;
                if y > under {
                    break;
                }
                if y < over {
                    continue;
                }
                let away = (y - top).abs() / (base - top).abs().max(1.0);
                let dense = match scene.ramp {
                    Ramp::Down => 1.0 - away,
                    Ramp::Up => away,
                    Ramp::Even => 0.5,
                };
                if dense > threshold(row, column) {
                    let corner = Offset::new(x - scene.dot / 2.0, y - scene.dot / 2.0);
                    dots.add_rect(Rect::from_origin_size(
                        corner,
                        Size::new(scene.dot, scene.dot),
                    ));
                }
            }
        }
        let paint = Paint::new().color(fade(own, 0.75));
        canvas.draw_path(Arc::new(dots.build()), &paint, FillRule::NonZero);
        let path = Arc::new(trace(&points, Curve::Monotone).build());
        canvas.draw_path(path, &stroke(own, 2.0), FillRule::NonZero);
        if let Some(point) = scene.hovered.and_then(|at| points.get(at)) {
            canvas.draw_circle(*point, 5.0, &Paint::new().color(theme.background));
            canvas.draw_circle(*point, 3.5, &Paint::new().color(own));
        }
    }
}

impl From<DitheredArea> for Widget {
    fn from(value: DitheredArea) -> Self {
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
