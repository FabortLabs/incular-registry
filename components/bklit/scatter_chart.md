# Scatter chart

Points placed by two values, to see how these go together.

```sh
cargo incular add bklit/scatter_chart
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, evilcharts/frame, theme

## Usage

```rust
use crate::ui::bklit::scatter_chart::ScatterChart;
use incular::prelude::*;

pub fn preview() -> Widget {
    let small = [
        [12.0, 31.0],
        [18.0, 38.0],
        [22.0, 35.0],
        [27.0, 44.0],
        [31.0, 49.0],
    ];
    let large = [
        [35.0, 42.0],
        [41.0, 55.0],
        [46.0, 51.0],
        [52.0, 63.0],
        [58.0, 60.0],
    ];
    let teams = [("Small teams", small), ("Large teams", large)];
    ScatterChart::new("Projects", "Weeks", "Tasks", teams).into()
}
```

## ui/bklit/scatter_chart.rs

```rust
//! Points placed by two values, to see how these go together.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::{
        chart::{HEIGHT, Scale, color, legend, number},
        frame::{AXIS_WIDTH, Detail, LABEL_HEIGHT, grid, ticks, tooltip},
    },
    theme::Theme,
};
use incular::{
    config::{Clip, StackFit},
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::rc::Rc;

/// Up to three groups of points: more colours are hard to tell apart when
/// they mix.
#[derive(Clone, Debug)]
pub struct ScatterChart {
    label: String,
    axes: [String; 2],
    groups: Rc<[(String, Vec<[f32; 2]>)]>,
}

/// A group and a point in it.
type Place = (usize, usize);

impl ScatterChart {
    /// `label` says what the chart shows, for assistive technology. `x` and
    /// `y` name the values of a point.
    #[must_use]
    pub fn new<P: IntoIterator<Item = [f32; 2]>>(
        label: impl Into<String>,
        x: impl Into<String>,
        y: impl Into<String>,
        groups: impl IntoIterator<Item = (impl Into<String>, P)>,
    ) -> Self {
        Self {
            label: label.into(),
            axes: [x.into(), y.into()],
            groups: groups
                .into_iter()
                .take(3)
                .map(|(name, points)| {
                    let points = points.into_iter();
                    let finite = points.filter(|[x, y]| x.is_finite() && y.is_finite());
                    (name.into(), finite.collect())
                })
                .collect(),
        }
    }

    fn scales(&self) -> [Scale; 2] {
        [0, 1].map(|axis| {
            let points = self.groups.iter().flat_map(|(_, points)| points);
            Scale::fitting(points.map(|point| point[axis]))
        })
    }

    fn build(&self, theme: Theme, hovered: &Signal<Option<Place>>) -> Widget {
        let [x, y] = self.scales();
        let style = Theme::small(theme.muted_foreground);
        let mut sections: Vec<Widget> = Vec::new();
        if self.groups.len() > 1 {
            let names = self.groups.iter().map(|(name, _)| (name.clone(), None));
            sections.push(legend(&theme, names));
        }
        sections.push(Text::new(self.axes[1].clone()).style(style.clone()).into());
        let plot = Row::new([
            SizedBox::new()
                .width(AXIS_WIDTH)
                .child(ticks(&theme, y))
                .into(),
            Widget::from(Expanded::new(self.plot(theme, [x, y], hovered))),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        sections.push(Expanded::new(plot).into());
        sections.push(numbers(&theme, x));
        let axis = Text::new(self.axes[0].clone())
            .style(style)
            .align(TextAlign::Right);
        sections.push(axis.into());
        let chart = Column::new(sections)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let spoken = self.groups.iter().map(|(name, points)| {
            let points: Vec<String> = points
                .iter()
                .map(|[x, y]| format!("{} and {}", number(*x), number(*y)))
                .collect();
            format!("{name}: {}", points.join(", "))
        });
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(format!(
                "{}, {} and {}",
                self.label, self.axes[0], self.axes[1]
            ))
            .value(spoken.collect::<Vec<_>>().join("; "))
            .into()
    }

    fn plot(&self, theme: Theme, scales: [Scale; 2], hovered: &Signal<Option<Place>>) -> Widget {
        let (chart, hovered) = (self.clone(), hovered.clone());
        LayoutBuilder::new(move |_, constraints| {
            let size = Size::new(constraints.max_width(), constraints.max_height());
            let at = hovered.get();
            let scene = Scene {
                groups: chart.groups.clone(),
                scales,
                hovered: at,
                colors: [0, 1, 2].map(|index| color(&theme, index)),
                grid: theme.border,
                surface: theme.background,
            };
            let mut layers = vec![filling(scene, draw)];
            layers.extend(at.and_then(|at| chart.tooltip(&theme, scales, size, at)));
            let (enter, leave) = (hovered.clone(), hovered.clone());
            let groups = chart.groups.clone();
            MouseRegion::new(
                Stack::new(layers)
                    .fit(StackFit::Expand)
                    .clip_behavior(Clip::None),
            )
            .on_hover(move |event| {
                enter.set(nearest(&groups, scales, size, event.local_position));
            })
            .on_exit(move |_| {
                leave.set(None);
            })
            .into()
        })
        .into()
    }

    fn tooltip(
        &self,
        theme: &Theme,
        scales: [Scale; 2],
        size: Size,
        (group, index): Place,
    ) -> Option<Widget> {
        let (name, points) = self.groups.get(group)?;
        let point = points.get(index)?;
        let details = self.axes.iter().zip(point).map(|(name, value)| Detail {
            color: None,
            name: name.clone(),
            value: number(*value),
        });
        let place = position(scales, size, *point);
        let tip = Positioned::new(tooltip(theme, name.clone(), details.collect())).top(0.0);
        // On whichever side has the room.
        let tip = if place.x < size.width / 2.0 {
            tip.left(place.x + 12.0)
        } else {
            tip.right(size.width - place.x + 12.0)
        };
        Some(tip.into())
    }
}

/// The numbers along the bottom.
fn numbers(theme: &Theme, scale: Scale) -> Widget {
    const WIDTH: f32 = 48.0;
    let style = Theme::small(theme.muted_foreground);
    let row = LayoutBuilder::new(move |_, constraints| {
        let width = constraints.max_width();
        let numbers = scale.ticks().map(|tick| {
            let text = Text::new(number(tick))
                .style(style.clone())
                .align(TextAlign::Center)
                .max_lines(Some(1));
            Positioned::new(text)
                .left(scale.share(tick).mul_add(width, -WIDTH / 2.0))
                .width(WIDTH)
                .top(0.0)
        });
        Stack::new(numbers).clip_behavior(Clip::None).into()
    });
    Padding::new(
        EdgeInsets::only(AXIS_WIDTH, 0.0, 0.0, 0.0),
        SizedBox::new().height(LABEL_HEIGHT).child(row),
    )
    .into()
}

fn position([x, y]: [Scale; 2], size: Size, point: [f32; 2]) -> Offset {
    Offset::new(
        x.share(point[0]) * size.width,
        (1.0 - y.share(point[1])) * size.height,
    )
}

/// The point next to the pointer, if one is close.
fn nearest(
    groups: &[(String, Vec<[f32; 2]>)],
    scales: [Scale; 2],
    size: Size,
    pointer: Offset,
) -> Option<Place> {
    const REACH: f32 = 24.0;
    let distance = |point: [f32; 2]| {
        let place = position(scales, size, point);
        (place.x - pointer.x).hypot(place.y - pointer.y)
    };
    groups
        .iter()
        .enumerate()
        .flat_map(|(group, (_, points))| {
            points
                .iter()
                .enumerate()
                .map(move |(index, point)| ((group, index), distance(*point)))
        })
        .filter(|(_, distance)| *distance <= REACH)
        .min_by(|(_, one), (_, other)| one.total_cmp(other))
        .map(|(place, _)| place)
}

#[derive(PartialEq)]
struct Scene {
    groups: Rc<[(String, Vec<[f32; 2]>)]>,
    scales: [Scale; 2],
    hovered: Option<Place>,
    colors: [Color; 3],
    grid: Color,
    surface: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    const DOT: f32 = 4.5;
    let [x, y] = scene.scales;
    grid(canvas, size, y, scene.grid);
    for tick in x.ticks() {
        let across = x.share(tick) * size.width;
        canvas.draw_line(
            Offset::new(across, 0.0),
            Offset::new(across, size.height),
            &stroke(scene.grid, 1.0),
        );
    }
    let mut dot = |place: Offset, radius: f32, color: Color| {
        // The ring keeps points apart where they overlap.
        canvas.draw_circle(place, radius + 1.5, &Paint::new().color(scene.surface));
        canvas.draw_circle(place, radius, &Paint::new().color(color));
    };
    for ((_, points), color) in scene.groups.iter().zip(scene.colors) {
        for point in points {
            dot(position(scene.scales, size, *point), DOT, fade(color, 0.9));
        }
    }
    if let Some((group, index)) = scene.hovered
        && let Some(point) = scene.groups.get(group).and_then(|(_, all)| all.get(index))
        && let Some(color) = scene.colors.get(group)
    {
        dot(position(scene.scales, size, *point), DOT * 1.5, *color);
    }
}

impl From<ScatterChart> for Widget {
    fn from(value: ScatterChart) -> Self {
        let chart = Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        );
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
