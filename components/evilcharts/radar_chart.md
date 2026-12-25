# Radar chart

Several qualities of a few things, as shapes on a web.

```sh
cargo incular add evilcharts/radar_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::evilcharts::{chart::Series, radar_chart::RadarChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars).into()
}
```

## ui/evilcharts/radar_chart.rs

```rust
//! Several qualities of a few things, as shapes on a web.

use super::{
    super::{
        drawing::{center, drawing, fade, stroke},
        motion::glide,
        theme::Theme,
    },
    chart::{Scale, Series, color, description, legend},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

/// The shapes overlap, so keep it to three.
#[derive(Clone, Debug)]
pub struct RadarChart {
    label: String,
    qualities: Rc<[String]>,
    series: Rc<[Series]>,
    size: f32,
}

impl RadarChart {
    /// `label` says what the chart shows, for assistive technology. Each
    /// series has a value for every quality, from 0 up.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        qualities: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
    ) -> Self {
        Self {
            label: label.into(),
            qualities: qualities.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            size: 180.0,
        }
    }

    /// The width of the web, without the names around it.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const NAME: Size = Size {
            width: 88.0,
            height: 16.0,
        };
        let scale = Scale::around(
            self.series
                .iter()
                .flat_map(|series| series.values.iter().copied()),
        );
        let shapes: Rc<[(Rc<[f32]>, Color)]> = self
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                let shares = (0..self.qualities.len())
                    .map(|quality| (series.at(quality) / scale.high).max(0.0))
                    .collect();
                (shares, color(theme, index))
            })
            .collect();
        let count = u16::try_from(self.qualities.len()).unwrap_or(u16::MAX);
        let (size, line) = (self.size, theme.border);
        let web = glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
            let web = Web {
                count,
                shapes: shapes.clone(),
                grown,
                line,
            };
            drawing(Size::new(size, size), web, draw)
        });
        let (width, height) = (
            NAME.width.mul_add(2.0, size),
            NAME.height.mul_add(3.0, size),
        );
        let middle = Offset::new(width / 2.0, height / 2.0);
        let mut layers: Vec<Widget> = vec![
            Positioned::new(web)
                .left(NAME.width)
                .top(NAME.height * 1.5)
                .into(),
        ];
        layers.extend(self.qualities.iter().zip(0_u16..).map(|(name, index)| {
            let place = spoke(middle, size / 2.0 + 14.0, index, count);
            // Names at the sides start or end at the web.
            let shift = ((place.x - middle.x) / (size / 2.0)).clamp(-1.0, 1.0);
            let align = match shift {
                side if side > 0.2 => TextAlign::Left,
                side if side < -0.2 => TextAlign::Right,
                _ => TextAlign::Center,
            };
            let left = match align {
                TextAlign::Left => place.x - 4.0,
                TextAlign::Right => place.x - NAME.width + 4.0,
                _ => place.x - NAME.width / 2.0,
            };
            let name = Text::new(name.clone())
                .style(Theme::small(theme.muted_foreground))
                .align(align)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Positioned::new(name)
                .left(left)
                .top(place.y - NAME.height / 2.0)
                .width(NAME.width)
                .into()
        }));
        let chart = SizedBox::new()
            .width(width)
            .height(height)
            .child(Stack::new(layers));
        let mut sections: Vec<Widget> = vec![chart.into()];
        if self.series.len() > 1 {
            let names = self.series.iter().map(|series| (series.name.clone(), None));
            sections.push(legend(theme, names));
        }
        let chart = Column::new(sections)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(description(&self.qualities, &self.series))
            .into()
    }
}

/// The point `radius` out from `middle` along spoke `index` of `count`.
fn spoke(middle: Offset, radius: f32, index: u16, count: u16) -> Offset {
    let angle = (f32::from(index) / f32::from(count.max(1))).mul_add(TAU, -FRAC_PI_2);
    let (sin, cos) = angle.sin_cos();
    Offset::new(cos.mul_add(radius, middle.x), sin.mul_add(radius, middle.y))
}

#[derive(PartialEq)]
struct Web {
    count: u16,
    shapes: Rc<[(Rc<[f32]>, Color)]>,
    grown: f32,
    line: Color,
}

fn draw(web: &Web, canvas: &mut Canvas, size: Size) {
    const RINGS: u8 = 4;
    let (middle, radius) = (center(size), size.width / 2.0 - 2.0);
    let polygon = |shares: &dyn Fn(usize) -> f32| {
        let corners: Vec<Offset> = (0..web.count)
            .map(|index| spoke(middle, radius * shares(index.into()), index, web.count))
            .collect();
        let mut path = Path::builder();
        path.add_polygon(&corners, true);
        Arc::new(path.build())
    };
    let line = stroke(web.line, 1.0);
    for ring in 1..=RINGS {
        let share = f32::from(ring) / f32::from(RINGS);
        canvas.draw_path(polygon(&|_| share), &line, FillRule::NonZero);
    }
    for index in 0..web.count {
        canvas.draw_line(middle, spoke(middle, radius, index, web.count), &line);
    }
    for (shares, color) in web.shapes.iter() {
        let shape = polygon(&|index| shares.get(index).copied().unwrap_or_default() * web.grown);
        let wash = Paint::new().color(fade(*color, 0.12));
        canvas.draw_path(shape.clone(), &wash, FillRule::NonZero);
        canvas.draw_path(shape, &stroke(*color, 2.0), FillRule::NonZero);
    }
}

impl From<RadarChart> for Widget {
    fn from(value: RadarChart) -> Self {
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
