# Live line chart

A line that moves on as values come in.

```sh
cargo incular add bklit/live_line_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, motion, theme

## Usage

```rust
use crate::ui::{bklit::live_line_chart::LiveLineChart, timer::every};
use incular::prelude::*;
use std::time::Duration;

/// The value of a made-up measurement at a second.
fn load(second: u16) -> f32 {
    let at = f32::from(second);
    (at * 0.31)
        .sin()
        .mul_add(9.0, (at * 0.83).cos().mul_add(5.0, 42.0))
}

pub fn preview() -> Widget {
    const PERIOD: Duration = Duration::from_millis(800);
    let values = Signal::new((0..32).map(load).collect::<Vec<f32>>());
    let (next, list) = (std::cell::Cell::new(32), values.clone());
    let chart = LiveLineChart::new("Load in percent", values).period(PERIOD);
    let tick = move || {
        let second = next.get();
        next.set(second + 1);
        list.update(|values| {
            values.remove(0);
            values.push(load(second));
        });
    };
    every(PERIOD, Signal::new(true), tick, chart)
}
```

## ui/bklit/live_line_chart.rs

```rust
//! A line that moves on as values come in.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{HEIGHT, Scale, color, float, number},
        frame::{AXIS_WIDTH, grid, ticks},
    },
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
    widgets::ExcludeSemantics,
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// Put each new value at the end of the signal's list, and take old ones away
/// when you like: only the last ones are shown.
#[derive(Clone)]
pub struct LiveLineChart {
    label: String,
    values: Signal<Vec<f32>>,
    shown: usize,
    period: Duration,
}

impl LiveLineChart {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, values: Signal<Vec<f32>>) -> Self {
        Self {
            label: label.into(),
            values,
            shown: 30,
            period: Duration::from_secs(1),
        }
    }

    /// How many values are seen at once.
    #[must_use]
    pub fn shown(mut self, count: usize) -> Self {
        self.shown = count.max(2);
        self
    }

    /// How often a value comes, for the line to move on smoothly.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    fn build(&self, moved: &Moved, theme: Theme) -> Widget {
        let values = self.values.get();
        // One more than is seen, which is going out at the left.
        let start = values.len().saturating_sub(self.shown + 1);
        let last: Rc<[f32]> = values.get(start..).unwrap_or_default().into();
        let scale = Scale::fitting(last.iter().copied());
        let round = moved.next(&last);
        let scene = Scene {
            values: last.clone(),
            count: self.shown,
            scale,
            gone: 0.0,
            mark: color(&theme, 0),
            grid: theme.border,
            surface: theme.background,
        };
        let scene = Rc::new(scene);
        let line = glide(round - 1.0, round, self.period, move |at| {
            let scene = Scene {
                values: scene.values.clone(),
                gone: (at - round + 1.0).clamp(0.0, 1.0),
                ..*scene
            };
            filling(scene, draw)
        });
        let now = last.last().copied();
        let badge = now.map(|now| {
            let text = Theme::small(theme.background).font_weight(FontWeight::MEDIUM);
            let badge = Container::new()
                .padding(EdgeInsets::symmetric(6.0, 2.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.foreground)
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(Text::new(number(now)).style(text).max_lines(Some(1)));
            Positioned::new(badge).right(0.0).top(0.0).into()
        });
        let layers = std::iter::once(Positioned::fill(line).into()).chain(badge);
        let plot = Stack::new(layers.collect::<Vec<Widget>>()).clip_behavior(Clip::None);
        let chart = Row::new([
            SizedBox::new()
                .width(AXIS_WIDTH)
                .child(ticks(&theme, scale))
                .into(),
            Widget::from(Expanded::new(plot)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(now.map_or_else(String::new, number))
            .into()
    }
}

/// Counts the changes, so that the line glides on from each to the next.
#[derive(Default)]
struct Moved(std::cell::RefCell<(f32, Rc<[f32]>)>);

impl Moved {
    fn next(&self, values: &Rc<[f32]>) -> f32 {
        let mut state = self.0.borrow_mut();
        if state.1 != *values {
            state.0 += 1.0;
            state.1 = values.clone();
        }
        state.0
    }
}

#[derive(PartialEq)]
struct Scene {
    values: Rc<[f32]>,
    count: usize,
    scale: Scale,
    /// How far the line has moved on for the last value, from 0 to 1.
    gone: f32,
    mark: Color,
    grid: Color,
    surface: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    /// The room for the dot at the end.
    const END: f32 = 12.0;
    grid(canvas, size, scene.scale, scene.grid);
    let step = (size.width - END) / (float(scene.count) - 1.0);
    let last = float(scene.values.len()) - 1.0;
    let y = |value: f32| (1.0 - scene.scale.share(value)) * size.height;
    let values = scene.values.iter().enumerate();
    let mut points: Vec<Offset> = values
        .map(|(index, value)| {
            let x = (last - float(index)).mul_add(-step, size.width - END);
            Offset::new((1.0 - scene.gone).mul_add(step, x), y(*value))
        })
        .collect();
    // The newest value comes out of the one before it.
    if let [.., before, newest] = points.as_mut_slice() {
        let part = |from: f32, to: f32| (to - from).mul_add(scene.gone, from);
        *newest = Offset::new(part(before.x, newest.x), part(before.y, newest.y));
    }
    if let [first, second, ..] = points.as_mut_slice()
        && first.x < 0.0
        && second.x > first.x
    {
        let part = -first.x / (second.x - first.x);
        *first = Offset::new(0.0, (second.y - first.y).mul_add(part.min(1.0), first.y));
    }
    let (Some(first), Some(newest)) = (points.first(), points.last()) else {
        return;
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
    area.line_to(Offset::new(newest.x, size.height))
        .line_to(Offset::new(first.x, size.height))
        .close();
    let stop = |offset, light| GradientStop {
        offset,
        color: fade(scene.mark, light),
    };
    let stops = GradientStops::new(vec![stop(0.0, 0.25), stop(1.0, 0.0)]);
    let wash = LinearGradient::new(Offset::ZERO, Offset::new(0.0, size.height), stops);
    let wash = Paint::new().brush(wash);
    canvas.draw_path(Arc::new(area.build()), &wash, FillRule::NonZero);
    let path = Arc::new(line().build());
    canvas.draw_path(path, &stroke(scene.mark, 2.0), FillRule::NonZero);
    canvas.draw_circle(*newest, 9.0, &Paint::new().color(fade(scene.mark, 0.25)));
    canvas.draw_circle(*newest, 5.0, &Paint::new().color(scene.surface));
    canvas.draw_circle(*newest, 3.5, &Paint::new().color(scene.mark));
}

impl From<LiveLineChart> for Widget {
    fn from(value: LiveLineChart) -> Self {
        let chart = Self::with_mounted_value(Moved::default, move |moved, context| {
            value.build(moved, Theme::of(context))
        });
        LimitedBox::new(chart).max_height(HEIGHT).into()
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
