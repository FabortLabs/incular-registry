# Chart

Bars, lines and areas on the same axes, whose legend shows and hides them.

```sh
cargo incular add chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, motion, pressable, theme

## Usage

```rust
use crate::ui::chart::{Chart, ChartCurve, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 173.0, 209.0, 214.0];

pub fn preview() -> Widget {
    let series = [
        ChartSeries::bars("Visitors", DESKTOP),
        ChartSeries::line("Last year", [150.0, 220.0, 260.0, 190.0, 180.0, 230.0]).dots(),
    ];
    Chart::new("Visitors per month", MONTHS, series)
        .curve(ChartCurve::Smooth)
        .into()
}
```

## Examples

### Areas on each other

Press a name to hide that series.

```rust
use crate::ui::chart::{Chart, ChartCurve, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 173.0, 209.0, 214.0];

const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

pub fn stacked_areas() -> Widget {
    let series = [
        ChartSeries::area("Desktop", DESKTOP),
        ChartSeries::area("Mobile", MOBILE),
    ];
    Chart::new("All visitors per month", MONTHS, series)
        .curve(ChartCurve::Smooth)
        .stacked()
        .into()
}
```

### Bars on each other

```rust
use crate::ui::chart::{Chart, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 173.0, 209.0, 214.0];

const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

pub fn stacked_bars() -> Widget {
    let series = [
        ChartSeries::bars("Desktop", DESKTOP),
        ChartSeries::bars("Mobile", MOBILE),
    ];
    Chart::new("All visitors per month", MONTHS, series)
        .stacked()
        .into()
}
```

### With values

```rust
use crate::ui::chart::{Chart, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

pub fn values() -> Widget {
    let change = [42.0, 58.0, -24.0, 31.0, -12.0, 47.0];
    Chart::new(
        "Change per month",
        MONTHS,
        [ChartSeries::bars("Change", change)],
    )
    .values()
    .into()
}
```

### Steps

```rust
use crate::ui::chart::{Chart, ChartCurve, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

pub fn steps() -> Widget {
    Chart::new(
        "Price per month",
        MONTHS,
        [ChartSeries::area(
            "Price",
            [9.0, 9.0, 12.0, 12.0, 15.0, 14.0],
        )],
    )
    .curve(ChartCurve::Step)
    .into()
}
```

### Goal

A dashed line for what is planned.

```rust
use crate::ui::chart::{Chart, ChartSeries};
use incular::prelude::*;

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 173.0, 209.0, 214.0];

pub fn goal() -> Widget {
    let series = [
        ChartSeries::bars("Sales", DESKTOP),
        ChartSeries::line("Goal", [180.0, 200.0, 220.0, 240.0, 260.0, 280.0]).dashed(),
    ];
    Chart::new("Sales and the goal", MONTHS, series).into()
}
```

## ui/chart.rs

```rust
//! Bars, lines and areas on the same axes, whose legend shows and hides
//! them.

use super::{
    drawing::{dashes, fade, filling, readable, stroke},
    evilcharts::{
        chart::{HEIGHT, Scale, Series, color, description, number, swatch},
        frame::{BAR, Detail, Frame, GAP, bar, grid},
    },
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::{Clip, StackFit},
    painting::{GradientStop, GradientStops, LinearGradient, PathBuilder},
    prelude::*,
    rendering::FillRule,
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// How lines and the edges of areas get from one value to the next.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartCurve {
    #[default]
    Straight,
    /// Level at each value, so that it never goes past one.
    Smooth,
    /// Level all the way, with a jump in the middle.
    Step,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mark {
    Bars,
    Line,
    Area,
}

/// One named row of numbers and how to draw it.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    values: Series,
    mark: Mark,
    color: Option<Color>,
    dashed: bool,
    dots: bool,
}

impl ChartSeries {
    fn with(mark: Mark, name: String, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            values: Series::new(name, values),
            mark,
            color: None,
            dashed: false,
            dots: false,
        }
    }

    #[must_use]
    pub fn bars(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Bars, name.into(), values)
    }

    #[must_use]
    pub fn line(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Line, name.into(), values)
    }

    #[must_use]
    pub fn area(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self::with(Mark::Area, name.into(), values)
    }

    /// A colour of its own, in place of the one for its place in the chart.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Breaks the line, for a goal or a forecast.
    #[must_use]
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Puts a dot on every value of a line or area.
    #[must_use]
    pub fn dots(mut self) -> Self {
        self.dots = true;
        self
    }
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise.
#[derive(Clone, Debug)]
pub struct Chart {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[ChartSeries]>,
    curve: ChartCurve,
    stacked: bool,
    values: bool,
}

impl Chart {
    /// `label` says what the chart shows, for assistive technology. Give the
    /// chart a visible title too.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = ChartSeries>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            curve: ChartCurve::default(),
            stacked: false,
            values: false,
        }
    }

    #[must_use]
    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Puts bars on top of bars, and areas on top of areas, for the parts of a
    /// whole. In them values below 0 count as 0.
    #[must_use]
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    /// Writes each value over its bar or point. For a chart with few of them.
    #[must_use]
    pub fn values(mut self) -> Self {
        self.values = true;
        self
    }

    /// The series that show, each from where to where.
    fn shapes(&self, theme: &Theme, hidden: &[usize]) -> Vec<Shape> {
        let count = self.categories.len();
        let mut sums = [vec![0.0_f32; count], vec![0.0_f32; count]];
        let shown = self.series.iter().enumerate();
        shown
            .filter(|(index, _)| !hidden.contains(index))
            .map(|(index, series)| {
                let own = (0..count).map(|place| series.values.at(place));
                let sums = match series.mark {
                    Mark::Bars => Some(&mut sums[0]),
                    Mark::Area => Some(&mut sums[1]),
                    Mark::Line => None,
                };
                let spans = match sums.filter(|_| self.stacked) {
                    None => own.map(|value| [0.0, value]).collect(),
                    Some(sums) => own
                        .zip(sums)
                        .map(|(value, sum)| {
                            let from = *sum;
                            *sum += value.max(0.0);
                            [from, *sum]
                        })
                        .collect(),
                };
                Shape {
                    mark: series.mark,
                    color: series.color.unwrap_or_else(|| color(theme, index)),
                    dashed: series.dashed,
                    dots: series.dots,
                    spans,
                }
            })
            .collect()
    }

    fn build(&self, theme: Theme, hidden: &Signal<Vec<usize>>) -> Widget {
        let gone = hidden.get();
        let shapes: Rc<[Shape]> = self.shapes(&theme, &gone).into();
        let ends = shapes
            .iter()
            .flat_map(|shape| shape.spans.iter().flatten().copied());
        let scale = Scale::around(ends);
        let shown = |index: usize| !gone.contains(&index);
        let kept: Vec<(String, Color, Series)> = self
            .series
            .iter()
            .enumerate()
            .filter(|(index, _)| shown(*index))
            .map(|(index, series)| {
                let color = series.color.unwrap_or_else(|| color(&theme, index));
                (series.values.name.clone(), color, series.values.clone())
            })
            .collect();
        let spoken: Vec<Series> = kept.iter().map(|(.., values)| values.clone()).collect();
        let (count, curve, values) = (self.categories.len(), self.curve, self.values);
        let stacked = self.stacked;
        let frame = Frame {
            label: self.label.clone(),
            spoken: description(&self.categories, &spoken),
            categories: self.categories.clone(),
            scale,
            legend: None,
            marks: Rc::new(move |hovered| {
                let shapes = shapes.clone();
                let marks = glide(0.0, 1.0, Duration::from_millis(500), {
                    let shapes = shapes.clone();
                    move |grown| {
                        let scene = Scene {
                            shapes: shapes.clone(),
                            count,
                            scale,
                            curve,
                            stacked,
                            hovered,
                            grown,
                            theme,
                        };
                        filling(scene, draw)
                    }
                });
                if values {
                    let numbers = numbers(theme, shapes, scale, count, stacked);
                    Stack::new([marks, numbers]).fit(StackFit::Expand).into()
                } else {
                    marks
                }
            }),
            details: Rc::new(move |index| {
                let details = kept.iter().map(|(name, color, values)| Detail {
                    color: Some(*color),
                    name: name.clone(),
                    value: number(values.at(index)),
                });
                details.collect()
            }),
        };
        // One series is named by the title of the chart.
        if self.series.len() < 2 {
            return frame.into();
        }
        let chart = Column::new([
            self.legend(theme, hidden),
            Expanded::new(Widget::from(frame)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
        LimitedBox::new(chart).max_height(HEIGHT).into()
    }

    /// The names of the series, which show and hide them.
    fn legend(&self, theme: Theme, hidden: &Signal<Vec<usize>>) -> Widget {
        let gone = hidden.get();
        let entries = self.series.iter().enumerate().map(|(index, series)| {
            let shown = !gone.contains(&index);
            let name = series.values.name.clone();
            let color = series.color.unwrap_or_else(|| color(&theme, index));
            let hidden = hidden.clone();
            Pressable::new(name.clone(), move |theme, state| {
                let text = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let mut style = Theme::small(text);
                if !shown {
                    style = style.decoration(TextDecoration::LINE_THROUGH);
                }
                let color = if shown { color } else { theme.border };
                let row = Row::new([swatch(color), Text::new(name.clone()).style(style).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(6.0);
                Padding::new(EdgeInsets::symmetric(4.0, 4.0), row).into()
            })
            .radius(4.0)
            .semantics(move |semantics| semantics.toggled(shown))
            .on_press(move || {
                hidden.update(|hidden| {
                    if shown {
                        hidden.push(index);
                    } else {
                        hidden.retain(|other| *other != index);
                    }
                });
            })
        });
        let legend = Wrap::new(entries).spacing(8.0).run_spacing(2.0);
        Semantics::new(legend)
            .role(SemanticRole::Group)
            .label("Series")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<Chart> for Widget {
    fn from(value: Chart) -> Self {
        Self::with_mounted_value(
            || Signal::new(Vec::new()),
            move |hidden, context| value.build(Theme::of(context), hidden),
        )
    }
}

#[derive(Debug, PartialEq)]
struct Shape {
    mark: Mark,
    color: Color,
    dashed: bool,
    dots: bool,
    /// Where each value starts and ends.
    spans: Vec<[f32; 2]>,
}

#[derive(PartialEq)]
struct Scene {
    shapes: Rc<[Shape]>,
    count: usize,
    scale: Scale,
    curve: ChartCurve,
    stacked: bool,
    hovered: Option<usize>,
    /// How far the marks have grown, from 0 to 1.
    grown: f32,
    theme: Theme,
}

impl Scene {
    fn band(&self, size: Size) -> f32 {
        size.width / float(self.count.max(1))
    }

    fn y(&self, value: f32, size: Size) -> f32 {
        (1.0 - self.scale.share(value * self.grown)) * size.height
    }

    /// One of the two edges of a shape.
    fn points(&self, shape: &Shape, edge: usize, size: Size) -> Vec<Offset> {
        let band = self.band(size);
        let spans = shape.spans.iter().enumerate();
        spans
            .map(|(index, span)| Offset::new((float(index) + 0.5) * band, self.y(span[edge], size)))
            .collect()
    }
}

fn float(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let band = scene.band(size);
    let bars = scene.shapes.iter().filter(|shape| shape.mark == Mark::Bars);
    let bars: Vec<&Shape> = bars.collect();
    if let Some(index) = scene.hovered {
        let x = float(index) * band;
        if bars.is_empty() {
            let (from, to) = (Offset::new(x + band / 2.0, 0.0), size.height);
            let line = stroke(scene.theme.input, 1.0);
            canvas.draw_line(from, Offset::new(from.x, to), &line);
        } else {
            let wash = Rect::from_origin_size(Offset::new(x, 0.0), Size::new(band, size.height));
            canvas.draw_rect(wash, &Paint::new().color(scene.theme.accent));
        }
    }
    grid(canvas, size, scene.scale, scene.theme.border);
    let layout = Bars::new(band, bars.len(), scene.stacked);
    for index in 0..scene.count {
        let top = bars
            .iter()
            .rposition(|shape| shape.spans.get(index).is_some_and(|[from, to]| to > from));
        for (place, shape) in bars.iter().enumerate() {
            let Some([from, to]) = shape.spans.get(index).copied() else {
                continue;
            };
            // The gap is taken from the bottom of what is on top.
            let gap = if from > 0.0 { GAP } else { 0.0 };
            let (base, end) = (scene.y(from, size) - gap, scene.y(to, size));
            if scene.stacked && end >= base {
                continue;
            }
            let rounded = !scene.stacked || top == Some(place);
            let x = float(index).mul_add(band, layout.start(place));
            bar(canvas, x, layout.width, [base, end], rounded, shape.color);
        }
    }
    let areas = scene.shapes.iter().filter(|shape| shape.mark == Mark::Area);
    for shape in areas {
        wash(scene, shape, canvas, size);
    }
    let lines = scene.shapes.iter().filter(|shape| shape.mark != Mark::Bars);
    for shape in lines {
        line(scene, shape, canvas, size);
    }
}

/// Where the bars of one category are, from the start of its band.
struct Bars {
    width: f32,
    first: f32,
    step: f32,
}

impl Bars {
    fn new(band: f32, series: usize, stacked: bool) -> Self {
        if stacked || series < 2 {
            let width = (band * 0.6).clamp(1.0, 2.0 * BAR);
            return Self {
                width,
                first: (band - width) / 2.0,
                step: 0.0,
            };
        }
        let series = float(series);
        let width = (band * 0.8 / series - GAP).clamp(1.0, BAR);
        let group = series.mul_add(width + GAP, -GAP);
        Self {
            width,
            first: (band - group) / 2.0,
            step: width + GAP,
        }
    }

    fn start(&self, place: usize) -> f32 {
        float(place).mul_add(self.step, self.first)
    }
}

/// The colour under an area, which fades to the bottom.
fn wash(scene: &Scene, shape: &Shape, canvas: &mut Canvas, size: Size) {
    let upper = scene.points(shape, 1, size);
    let mut lower = scene.points(shape, 0, size);
    lower.reverse();
    let mut outline = trace(&upper, scene.curve);
    if let Some(first) = lower.first() {
        outline.line_to(*first);
    }
    follow(&mut outline, &lower, scene.curve);
    outline.close();
    let stop = |offset, opacity| GradientStop {
        offset,
        color: fade(shape.color, opacity),
    };
    let gradient = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, size.height),
        GradientStops::new(vec![stop(0.0, 0.4), stop(1.0, 0.05)]),
    );
    let paint = Paint::new().brush(gradient);
    canvas.draw_path(Arc::new(outline.build()), &paint, FillRule::NonZero);
}

fn line(scene: &Scene, shape: &Shape, canvas: &mut Canvas, size: Size) {
    let points = scene.points(shape, 1, size);
    let paint = stroke(shape.color, 2.0);
    if shape.dashed {
        for [from, to] in dashes(&sampled(&points, scene.curve), 4.0, 6.0) {
            canvas.draw_line(from, to, &paint);
        }
    } else {
        let path = trace(&points, scene.curve).build();
        canvas.draw_path(Arc::new(path), &paint, FillRule::NonZero);
    }
    for (index, point) in points.iter().enumerate() {
        if shape.dots || scene.hovered == Some(index) {
            // The ring keeps dots apart where lines meet.
            let ring = Paint::new().color(scene.theme.background);
            canvas.draw_circle(*point, 5.0, &ring);
            canvas.draw_circle(*point, 3.5, &Paint::new().color(shape.color));
        }
    }
}

fn trace(points: &[Offset], curve: ChartCurve) -> PathBuilder {
    let mut path = Path::builder();
    if let Some(first) = points.first() {
        path.move_to(*first);
    }
    follow(&mut path, points, curve);
    path
}

/// Goes on from the first of `points` to the others.
fn follow(path: &mut PathBuilder, points: &[Offset], curve: ChartCurve) {
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        let middle = f32::midpoint(from.x, to.x);
        let (near, far) = (Offset::new(middle, from.y), Offset::new(middle, to.y));
        match curve {
            ChartCurve::Straight => path.line_to(*to),
            ChartCurve::Smooth => path.cubic_to(near, far, *to),
            ChartCurve::Step => path.line_to(near).line_to(far).line_to(*to),
        };
    }
}

/// The same as [`trace`], in straight pieces.
fn sampled(points: &[Offset], curve: ChartCurve) -> Vec<Offset> {
    const PIECES: u8 = 16;
    let mut samples: Vec<Offset> = points.first().copied().into_iter().collect();
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        let middle = f32::midpoint(from.x, to.x);
        match curve {
            ChartCurve::Straight => {}
            ChartCurve::Smooth => samples.extend((1..PIECES).map(|piece| {
                let t = f32::from(piece) / f32::from(PIECES);
                let (after, before) = (t * t * 2.0_f32.mul_add(-t, 3.0), t * (1.0 - t) * 1.5);
                let x = (to.x - from.x).mul_add(t.powi(3) + before, from.x);
                Offset::new(x, (to.y - from.y).mul_add(after, from.y))
            })),
            ChartCurve::Step => {
                samples.push(Offset::new(middle, from.y));
                samples.push(Offset::new(middle, to.y));
            }
        }
        samples.push(*to);
    }
    samples
}

/// The values over the marks.
fn numbers(theme: Theme, shapes: Rc<[Shape]>, scale: Scale, count: usize, stacked: bool) -> Widget {
    const HEIGHT: f32 = 16.0;
    const WIDTH: f32 = 56.0;
    LayoutBuilder::new(move |_, constraints| {
        let (width, height) = (constraints.max_width(), constraints.max_height());
        let band = width / float(count.max(1));
        let bars = shapes.iter().filter(|shape| shape.mark == Mark::Bars);
        let layout = Bars::new(band, bars.count(), stacked);
        let mut bars = 0;
        let mut numbers: Vec<Widget> = Vec::new();
        for shape in &*shapes {
            let middle = if shape.mark == Mark::Bars {
                bars += 1;
                layout.start(bars - 1) + layout.width / 2.0
            } else {
                band / 2.0
            };
            for (index, [from, to]) in shape.spans.iter().copied().enumerate() {
                let y = (1.0 - scale.share(to)) * height;
                let is_bar = shape.mark == Mark::Bars;
                // Inside a stacked bar, over the others, under those below 0
                // if there is room.
                let (top, inside) = match (to < from, stacked && is_bar) {
                    (true, _) if y + HEIGHT + 2.0 > height => (y - HEIGHT - 4.0, is_bar),
                    (true, _) => (y + 2.0, false),
                    (false, true) => (y + 4.0, true),
                    (false, false) => (y - HEIGHT - 4.0, false),
                };
                let color = if inside {
                    readable(shape.color)
                } else {
                    theme.foreground
                };
                let text = Text::new(number(to - from))
                    .style(Theme::small(color))
                    .align(TextAlign::Center)
                    .max_lines(Some(1));
                let left = float(index).mul_add(band, middle) - WIDTH / 2.0;
                numbers.push(
                    Positioned::new(text)
                        .left(left)
                        .width(WIDTH)
                        .top(top)
                        .into(),
                );
            }
        }
        Stack::new(numbers)
            .fit(StackFit::Expand)
            .clip_behavior(Clip::None)
            .into()
    })
    .into()
}
```
