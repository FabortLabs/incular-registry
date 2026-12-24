//! Axes, grid and tooltip for the bar, line and area charts.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        motion::glide,
        theme::Theme,
    },
    chart::{Scale, Series, color, description, legend, number, swatch},
};
use incular::{
    config::{Clip, StackFit},
    painting::{CornerRadii, GradientStop, GradientStops, LinearGradient},
    prelude::*,
    widgets::ExcludeSemantics,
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

/// What the bar, line and area charts show. Its parent must bound it.
#[derive(Clone, Debug)]
pub struct Cartesian {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    mark: Mark,
    smooth: bool,
}

const AXIS_WIDTH: f32 = 44.0;
const LABEL_HEIGHT: f32 = 16.0;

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

    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let scale = self.scale();
        let mut sections: Vec<Widget> = Vec::new();
        // One series is named by the title of the chart.
        if self.series.len() > 1 {
            let names = self.series.iter().map(|series| (series.name.clone(), None));
            sections.push(legend(&theme, names));
        }
        let plot = Row::new([
            SizedBox::new()
                .width(AXIS_WIDTH)
                .child(ticks(&theme, scale))
                .into(),
            Widget::from(Expanded::new(self.plot(theme, scale, hovered))),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        sections.push(Expanded::new(plot).into());
        sections.push(self.names(&theme));
        let chart = Column::new(sections)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(description(&self.categories, &self.series))
            .into()
    }

    fn plot(&self, theme: Theme, scale: Scale, hovered: &Signal<Option<usize>>) -> Widget {
        let (value, hovered) = (self.clone(), hovered.clone());
        LayoutBuilder::new(move |_, constraints| {
            let count = u16::try_from(value.categories.len()).unwrap_or(u16::MAX);
            let band = constraints.max_width() / f32::from(count.max(1));
            let at = hovered.get();
            let mut layers = vec![value.marks(theme, scale, at)];
            if let Some(index) = at {
                let place = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
                let middle = (place + 0.5) * band;
                let tooltip = Positioned::new(value.tooltip(&theme, index)).top(0.0);
                // On whichever side has the room.
                let width = constraints.max_width();
                layers.push(
                    if middle < width / 2.0 {
                        tooltip.left(middle + 12.0)
                    } else {
                        tooltip.right(width - middle + 12.0)
                    }
                    .into(),
                );
            }
            let (enter, leave) = (hovered.clone(), hovered.clone());
            MouseRegion::new(
                Stack::new(layers)
                    .fit(StackFit::Expand)
                    .clip_behavior(Clip::None),
            )
            .on_hover(move |event| {
                let index =
                    (0..count).rfind(|index| f32::from(*index) * band <= event.local_position.x);
                enter.set(index.map(usize::from));
            })
            .on_exit(move |_| {
                leave.set(None);
            })
            .into()
        })
        .into()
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

    fn tooltip(&self, theme: &Theme, index: usize) -> Widget {
        let mut lines: Vec<Widget> = vec![
            Text::new(self.categories.get(index).cloned().unwrap_or_default())
                .style(Theme::small(theme.popover_foreground).font_weight(FontWeight::MEDIUM))
                .into(),
        ];
        lines.extend(self.series.iter().enumerate().map(|(place, series)| {
            Row::new([
                swatch(color(theme, place)),
                Text::new(series.name.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
                Text::new(number(series.at(index)))
                    .style(Theme::small(theme.popover_foreground).font_weight(FontWeight::MEDIUM))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
        }));
        Container::new()
            .padding(EdgeInsets::symmetric(10.0, 8.0))
            .decoration(theme.popover_decoration())
            .child(
                Column::new(lines)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(4.0),
            )
            .into()
    }

    /// The categories, or as many of them as fit side by side.
    fn names(&self, theme: &Theme) -> Widget {
        let (categories, style) = (
            self.categories.clone(),
            Theme::small(theme.muted_foreground),
        );
        let names = LayoutBuilder::new(move |_, constraints| {
            let count = u16::try_from(categories.len()).unwrap_or(u16::MAX).max(1);
            let band = constraints.max_width() / f32::from(count);
            let longest = categories
                .iter()
                .map(|name| name.chars().count())
                .max()
                .unwrap_or_default();
            // Seven units a letter is a little more than the font needs.
            let needed = f32::from(u16::try_from(longest).unwrap_or(u16::MAX)).mul_add(7.0, 8.0);
            let every = (1..=count)
                .find(|every| f32::from(*every) * band >= needed)
                .unwrap_or(count);
            let width = needed.max(band);
            let names =
                categories
                    .iter()
                    .zip(0..count)
                    .step_by(every.into())
                    .map(|(name, index)| {
                        let middle = (f32::from(index) + 0.5) * band;
                        let name = Text::new(name.clone())
                            .style(style.clone())
                            .align(TextAlign::Center)
                            .max_lines(Some(1));
                        Positioned::new(name)
                            .left(middle - width / 2.0)
                            .width(width)
                            .top(0.0)
                    });
            Stack::new(names).clip_behavior(Clip::None).into()
        });
        Padding::new(
            EdgeInsets::only(AXIS_WIDTH, 0.0, 0.0, 0.0),
            SizedBox::new().height(LABEL_HEIGHT).child(names),
        )
        .into()
    }
}

/// The numbers beside the grid lines.
fn ticks(theme: &Theme, scale: Scale) -> Widget {
    let style = Theme::small(theme.muted_foreground);
    LayoutBuilder::new(move |_, constraints| {
        let height = constraints.max_height();
        let ticks = scale.ticks().map(|tick| {
            let middle = (1.0 - scale.share(tick)) * height;
            Positioned::new(
                Text::new(number(tick))
                    .style(style.clone())
                    .align(TextAlign::Right)
                    .max_lines(Some(1)),
            )
            .left(0.0)
            .right(8.0)
            .top(middle - LABEL_HEIGHT / 2.0)
        });
        Stack::new(ticks)
            .fit(StackFit::Expand)
            .clip_behavior(Clip::None)
            .into()
    })
    .into()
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
    for tick in scene.scale.ticks() {
        let y = (1.0 - scene.scale.share(tick)) * size.height;
        let line = stroke(scene.grid, 1.0);
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &line);
    }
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

/// The thickest a bar gets; the rest of the band stays empty.
const BAR: f32 = 24.0;
/// The space between bars that touch.
const GAP: f32 = 2.0;
/// The corner radius at the end of a bar away from the baseline.
const CORNER: f32 = 4.0;

/// A bar from the baseline to `end`, rounded at the end.
fn bar(
    canvas: &mut Canvas,
    x: f32,
    width: f32,
    [base, end]: [f32; 2],
    rounded: bool,
    color: Color,
) {
    let (top, bottom) = (base.min(end), base.max(end));
    let corner = if rounded {
        CORNER.min(bottom - top).min(width / 2.0)
    } else {
        0.0
    };
    let upwards = end <= base;
    let (above, below) = if upwards {
        (corner, 0.0)
    } else {
        (0.0, corner)
    };
    let shape = RRect::new(
        Rect::from_origin_size(Offset::new(x, top), Size::new(width, bottom - top)),
        CornerRadii {
            top_left: above,
            top_right: above,
            bottom_left: below,
            bottom_right: below,
        },
    );
    canvas.draw_rrect(shape, &Paint::new().color(color));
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
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        )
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
