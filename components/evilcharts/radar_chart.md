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
    chart().into()
}

fn chart() -> RadarChart {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars)
}
```

## Examples

### Circles and dots

```rust
use crate::ui::evilcharts::{chart::Series, radar_chart::{RadarChart, RadarWeb}};
use incular::prelude::*;

pub fn circles() -> Widget {
    chart().web(RadarWeb::Circles).dots().into()
}

fn chart() -> RadarChart {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars)
}
```

### Lines

```rust
use crate::ui::evilcharts::{chart::Series, radar_chart::{RadarChart, RadarWeb}};
use incular::prelude::*;

pub fn lines() -> Widget {
    chart().web(RadarWeb::Rings).lines().into()
}

fn chart() -> RadarChart {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars)
}
```

### Glowing

```rust
use crate::ui::evilcharts::{chart::Series, radar_chart::{RadarChart, RadarWeb}};
use incular::prelude::*;

/// Lines
pub fn lines() -> Widget {
    chart().web(RadarWeb::Rings).lines().into()
}

pub fn glowing() -> Widget {
    chart().web(RadarWeb::Spokes).lines().glows().into()
}

fn chart() -> RadarChart {
    let qualities = ["Speed", "Reliability", "Comfort", "Safety", "Efficiency"];
    let cars = [
        Series::new("Coupe", [90.0, 60.0, 55.0, 70.0, 50.0]),
        Series::new("Estate", [55.0, 85.0, 90.0, 85.0, 75.0]),
    ];
    RadarChart::new("Two cars compared", qualities, cars)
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

/// What the web behind the shapes is made of.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RadarWeb {
    /// Rings with a corner at each quality, and a spoke to it.
    #[default]
    Corners,
    Circles,
    /// Rings without spokes.
    Rings,
    /// Only spokes.
    Spokes,
    Nothing,
}

/// The shapes overlap, so keep it to three.
#[derive(Clone, Debug)]
pub struct RadarChart {
    label: String,
    qualities: Rc<[String]>,
    series: Rc<[Series]>,
    size: f32,
    web: RadarWeb,
    filled: bool,
    glows: bool,
    dots: bool,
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
            web: RadarWeb::Corners,
            filled: true,
            glows: false,
            dots: false,
        }
    }

    /// The width of the web, without the names around it.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn web(mut self, web: RadarWeb) -> Self {
        self.web = web;
        self
    }

    /// Draws the outlines of the shapes only.
    #[must_use]
    pub const fn lines(mut self) -> Self {
        self.filled = false;
        self
    }

    /// The shapes shine in their own colors.
    #[must_use]
    pub const fn glows(mut self) -> Self {
        self.glows = true;
        self
    }

    /// A dot at every value.
    #[must_use]
    pub const fn dots(mut self) -> Self {
        self.dots = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const NAME: Size = Size {
            width: 88.0,
            height: 16.0,
        };
        let count = u16::try_from(self.qualities.len()).unwrap_or(u16::MAX);
        let size = self.size;
        let chart = self.picture(theme, count);
        let (width, height) = (
            NAME.width.mul_add(2.0, size),
            NAME.height.mul_add(3.0, size),
        );
        let middle = Offset::new(width / 2.0, height / 2.0);
        let mut layers: Vec<Widget> = vec![
            Positioned::new(chart)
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

impl RadarChart {
    /// The web and the shapes, without the names.
    fn picture(&self, theme: &Theme, count: u16) -> Widget {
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
        let (size, line) = (self.size, theme.border);
        let (web, glows, dots) = (self.web, self.glows, self.dots);
        let wash = if self.filled { 0.12 } else { 0.0 };
        glide(0.0, 1.0, Duration::from_millis(500), move |grown| {
            let area = Size::new(size, size);
            let shapes = Shapes {
                count,
                shapes: shapes.clone(),
                grown,
                wash,
                dots,
            };
            let shapes = Rc::new(shapes);
            let mut layers = vec![drawing(
                area,
                Behind {
                    count,
                    web,
                    line: stroke(line, 1.0),
                },
                draw_web,
            )];
            if glows {
                let light = drawing(area, shapes.clone(), draw_shapes);
                layers.push(ImageFiltered::blur(6.0, light).into());
            }
            layers.push(drawing(area, shapes, draw_shapes));
            Stack::new(layers).into()
        })
    }
}

/// The point `radius` out from `middle` along spoke `index` of `count`.
fn spoke(middle: Offset, radius: f32, index: u16, count: u16) -> Offset {
    let angle = (f32::from(index) / f32::from(count.max(1))).mul_add(TAU, -FRAC_PI_2);
    let (sin, cos) = angle.sin_cos();
    Offset::new(cos.mul_add(radius, middle.x), sin.mul_add(radius, middle.y))
}

#[derive(PartialEq)]
struct Shapes {
    count: u16,
    shapes: Rc<[(Rc<[f32]>, Color)]>,
    grown: f32,
    /// The opacity of the inside.
    wash: f32,
    dots: bool,
}

#[derive(PartialEq)]
struct Behind {
    count: u16,
    web: RadarWeb,
    line: Paint,
}

/// The space at the sides, for lines and dots.
const EDGE: f32 = 4.0;

fn polygon(corners: &[Offset]) -> Arc<Path> {
    let mut path = Path::builder();
    path.add_polygon(corners, true);
    Arc::new(path.build())
}

fn draw_web(behind: &Behind, canvas: &mut Canvas, size: Size) {
    const RINGS: u8 = 4;
    let (middle, radius) = (center(size), size.width / 2.0 - EDGE);
    let Behind { count, web, line } = behind;
    let (count, web) = (*count, *web);
    let rings = !matches!(web, RadarWeb::Spokes | RadarWeb::Nothing);
    for ring in (1..=RINGS).filter(|_| rings) {
        let radius = radius * f32::from(ring) / f32::from(RINGS);
        if web == RadarWeb::Circles {
            canvas.draw_circle(middle, radius, line);
        } else {
            let corners = (0..count).map(|index| spoke(middle, radius, index, count));
            let corners: Vec<Offset> = corners.collect();
            canvas.draw_path(polygon(&corners), line, FillRule::NonZero);
        }
    }
    let spokes = !matches!(web, RadarWeb::Rings | RadarWeb::Nothing);
    for index in (0..count).filter(|_| spokes) {
        canvas.draw_line(middle, spoke(middle, radius, index, count), line);
    }
}

fn draw_shapes(web: &Rc<Shapes>, canvas: &mut Canvas, size: Size) {
    let (middle, radius) = (center(size), size.width / 2.0 - EDGE);
    for (shares, color) in web.shapes.iter() {
        let corners = shares
            .iter()
            .zip(0_u16..)
            .map(|(share, index)| spoke(middle, radius * share * web.grown, index, web.count));
        let corners: Vec<Offset> = corners.collect();
        let shape = polygon(&corners);
        let wash = Paint::new().color(fade(*color, web.wash));
        canvas.draw_path(shape.clone(), &wash, FillRule::NonZero);
        canvas.draw_path(shape, &stroke(*color, 2.0), FillRule::NonZero);
        for corner in corners.into_iter().filter(|_| web.dots) {
            canvas.draw_circle(corner, 3.0, &Paint::new().color(*color));
        }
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
