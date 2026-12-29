//! Lines over time with what there is to know about them: goals, ranges,
//! deadlines, days off, trends, forecasts and remarks.

use super::{
    super::{
        drawing::{dashes, fade, filling, stroke},
        evilcharts::{
            chart::{Scale, Series, color, description, float, legend, number},
            curve::{Curve, follow, sampled, trace},
            frame::{Detail, Frame, grid},
        },
        theme::Theme,
    },
    pattern::{Pattern, fill},
};
use incular::{
    config::{Clip, StackFit},
    painting::ClipOp,
    prelude::*,
    rendering::FillRule,
};
use std::{ops::RangeInclusive, rc::Rc, sync::Arc};

/// Something to know about an [`AnnotatedChart`]. Categories and series are
/// given by their place, from 0.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    /// A value to reach, with its name.
    Goal { value: f32, name: String },
    /// The values between two are as they should be.
    Values { from: f32, to: f32, name: String },
    /// The categories from one to another belong together.
    Span {
        from: usize,
        to: usize,
        name: String,
    },
    /// Categories on which less is expected, such as weekends.
    Quiet(Vec<usize>),
    /// From this category on it is late.
    Deadline { at: usize, name: String },
    /// How far off a value could be, from its least to its most.
    Range {
        name: String,
        least: Series,
        most: Series,
    },
    /// The straight line that a series follows best.
    Trend { series: usize },
    /// A remark about one value of a series.
    Remark {
        series: usize,
        at: usize,
        text: String,
    },
    /// An event at the foot of a category.
    Event { at: usize, name: String },
}

/// Lines share the space with the notes, so use few of both.
#[derive(Clone, Debug)]
pub struct AnnotatedChart {
    label: String,
    categories: Rc<[String]>,
    series: Rc<[Series]>,
    notes: Rc<[Note]>,
    forecast: usize,
    pattern: Option<Pattern>,
    smooth: bool,
}

impl AnnotatedChart {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        categories: impl IntoIterator<Item = impl Into<String>>,
        series: impl IntoIterator<Item = Series>,
        notes: impl IntoIterator<Item = Note>,
    ) -> Self {
        Self {
            label: label.into(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().collect(),
            notes: notes.into_iter().collect(),
            forecast: 0,
            pattern: None,
            smooth: false,
        }
    }

    /// The last `count` values are not known yet but expected, so their line
    /// is dashed.
    #[must_use]
    pub const fn forecast(mut self, count: usize) -> Self {
        self.forecast = count;
        self
    }

    /// Fills the plot with a faint pattern in place of the grid.
    #[must_use]
    pub const fn background(mut self, pattern: Pattern) -> Self {
        self.pattern = Some(pattern);
        self
    }

    #[must_use]
    pub const fn smooth(mut self) -> Self {
        self.smooth = true;
        self
    }

    /// Every value that has to be seen.
    fn values(&self) -> Vec<f32> {
        let count = self.categories.len();
        let of = |series: &Series| (0..count).map(|at| series.at(at)).collect::<Vec<_>>();
        let mut values: Vec<f32> = self.series.iter().flat_map(of).collect();
        for note in self.notes.iter() {
            match note {
                Note::Goal { value, .. } => values.push(*value),
                Note::Values { from, to, .. } => values.extend([*from, *to]),
                Note::Range { least, most, .. } => {
                    values.extend(of(least));
                    values.extend(of(most));
                }
                _ => {}
            }
        }
        values
    }

    /// The notes in words.
    fn spoken(&self) -> String {
        let category = |at: &usize| self.categories.get(*at).cloned().unwrap_or_default();
        let named = |series: &usize| {
            let series = self.series.get(*series);
            series.map_or_else(String::new, |series| series.name.clone())
        };
        let mut said: Vec<String> = self
            .notes
            .iter()
            .filter_map(|note| {
                Some(match note {
                    Note::Goal { value, name } => format!("{name}: {}", number(*value)),
                    Note::Values { from, to, name } => {
                        format!("{name}: {} to {}", number(*from), number(*to))
                    }
                    Note::Span { from, to, name } => {
                        format!("{name}: {} to {}", category(from), category(to))
                    }
                    Note::Deadline { at, name }
                    | Note::Event { at, name }
                    | Note::Remark { at, text: name, .. } => {
                        format!("{name}: {}", category(at))
                    }
                    Note::Trend { series } => {
                        let (_, slope) = trend(self.series.get(*series)?, self.known());
                        let way = match slope {
                            slope if slope > 0.0 => "rises",
                            slope if slope < 0.0 => "falls",
                            _ => "stays level",
                        };
                        format!("{} {way}", named(series))
                    }
                    Note::Range { .. } | Note::Quiet(_) => return None,
                })
            })
            .collect();
        if self.forecast > 0 {
            said.push(format!("expected from {}", category(&self.known())));
        }
        said.join(". ")
    }

    /// How many values are not a forecast.
    fn known(&self) -> usize {
        self.categories.len().saturating_sub(self.forecast)
    }

    fn details(&self, theme: &Theme, index: usize) -> Vec<Detail> {
        let own = self
            .series
            .iter()
            .enumerate()
            .map(|(place, series)| Detail {
                color: Some(color(theme, place)),
                name: series.name.clone(),
                value: number(series.at(index)),
            });
        let ranges = self.notes.iter().filter_map(|note| match note {
            Note::Range { name, least, most } => Some(Detail {
                color: None,
                name: name.clone(),
                value: format!("{} – {}", number(least.at(index)), number(most.at(index))),
            }),
            _ => None,
        });
        own.chain(ranges).collect()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let scale = Scale::around(self.values());
        let mut spoken = description(&self.categories, &self.series);
        let notes = self.spoken();
        if !notes.is_empty() {
            spoken = format!("{spoken}. {notes}");
        }
        let names = self.series.iter().map(|series| (series.name.clone(), None));
        let (own, about, theme) = (self.clone(), self.clone(), *theme);
        Frame {
            label: self.label.clone(),
            spoken,
            categories: Rc::clone(&self.categories),
            scale,
            legend: (self.series.len() > 1).then(|| legend(&theme, names)),
            marks: Rc::new(move |hovered| {
                let scene = Scene {
                    chart: own.clone(),
                    scale,
                    hovered,
                    theme,
                };
                let names = LayoutBuilder::new({
                    let scene = scene.clone();
                    move |_, room| {
                        let size = Size::new(room.max_width(), room.max_height());
                        let names = scene.chart.notes.iter();
                        let names = names.filter_map(|note| scene.name(note, size));
                        Stack::new(names)
                            .fit(StackFit::Expand)
                            .clip_behavior(Clip::None)
                            .into()
                    }
                });
                Stack::new([filling(scene, draw), names.into()])
                    .fit(StackFit::Expand)
                    .clip_behavior(Clip::None)
                    .into()
            }),
            details: Rc::new(move |index| about.details(&theme, index)),
        }
        .into()
    }
}

/// The straight line through the first `known` values that is off the least:
/// its value at the first, and how much it rises with each.
#[must_use]
pub fn trend(series: &Series, known: usize) -> (f32, f32) {
    let count = float(known.max(1));
    let middle = (count - 1.0) / 2.0;
    let mean = (0..known).map(|at| series.at(at)).sum::<f32>() / count;
    let (mut together, mut spread) = (0.0f32, 0.0f32);
    for at in 0..known {
        let off = float(at) - middle;
        together = off.mul_add(series.at(at) - mean, together);
        spread = off.mul_add(off, spread);
    }
    let slope = if spread > 0.0 { together / spread } else { 0.0 };
    (slope.mul_add(-middle, mean), slope)
}

#[derive(Clone)]
struct Scene {
    chart: AnnotatedChart,
    scale: Scale,
    hovered: Option<usize>,
    theme: Theme,
}

impl PartialEq for Scene {
    fn eq(&self, other: &Self) -> bool {
        let (own, new) = (&self.chart, &other.chart);
        own.series == new.series
            && own.notes == new.notes
            && own.forecast == new.forecast
            && own.pattern == new.pattern
            && own.smooth == new.smooth
            && own.categories.len() == new.categories.len()
            && self.scale == other.scale
            && self.hovered == other.hovered
            && self.theme == other.theme
    }
}

/// How large a remark or name may be.
const NAME: f32 = 110.0;

impl Scene {
    fn band(&self, size: Size) -> f32 {
        size.width / float(self.chart.categories.len().max(1))
    }

    fn x(&self, at: usize, size: Size) -> f32 {
        (float(at) + 0.5) * self.band(size)
    }

    fn y(&self, value: f32, size: Size) -> f32 {
        (1.0 - self.scale.share(value)) * size.height
    }

    fn points(&self, series: &Series, places: RangeInclusive<usize>, size: Size) -> Vec<Offset> {
        let last = self.chart.categories.len();
        places
            .filter(|at| *at < last)
            .map(|at| Offset::new(self.x(at, size), self.y(series.at(at), size)))
            .collect()
    }

    /// The whole height, from the start of one category to the end of another.
    fn columns(&self, from: usize, to: usize, size: Size) -> Rect {
        let band = self.band(size);
        let left = float(from) * band;
        let right = ((float(to) + 1.0) * band).min(size.width);
        Rect::from_origin_size(
            Offset::new(left, 0.0),
            Size::new((right - left).max(0.0), size.height),
        )
    }

    const fn curve(&self) -> Curve {
        if self.chart.smooth {
            Curve::Monotone
        } else {
            Curve::Straight
        }
    }

    /// The words of a note, where they belong.
    fn name(&self, note: &Note, size: Size) -> Option<Widget> {
        let theme = &self.theme;
        let text = |text: &str, color: Color| {
            Text::new(text)
                .style(Theme::small(color).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let muted = theme.muted_foreground;
        // Beside a place, on whichever side has the room.
        let beside = |name: Text, x: f32, top: f32| {
            let left = x + NAME <= size.width;
            let align = if left {
                TextAlign::Left
            } else {
                TextAlign::Right
            };
            let name = Positioned::new(name.align(align)).top(top);
            if left {
                name.left(x + 6.0).width(NAME)
            } else {
                // It ends at the place.
                name.right(size.width - x + 6.0).width(NAME.min(x))
            }
        };
        let placed = match note {
            Note::Goal { value, name } => {
                let y = self.y(*value, size);
                let name = text(name, theme.foreground).align(TextAlign::Right);
                Positioned::new(name).right(4.0).top((y - 18.0).max(0.0))
            }
            Note::Values { to, name, .. } => {
                let y = self.y(*to, size);
                Positioned::new(text(name, muted)).left(6.0).top(y + 2.0)
            }
            Note::Span { from, name, .. } => {
                let x = self.columns(*from, *from, size).origin.x;
                beside(text(name, muted), x, 2.0)
            }
            Note::Deadline { at, name } => {
                let x = self.columns(*at, *at, size).origin.x;
                beside(text(name, theme.destructive_text()), x, 2.0)
            }
            Note::Remark {
                series,
                at,
                text: words,
            } => {
                let to = self.remark(*series, *at, size)?;
                let color = theme.foreground;
                let half = NAME / 2.0;
                let left = (to.x - half).clamp(0.0, (size.width - NAME).max(0.0));
                let name = text(words, color).align(TextAlign::Center);
                Positioned::new(name)
                    .left(left)
                    .width(NAME)
                    .top((to.y - 18.0).max(0.0))
            }
            Note::Event { at, name } => {
                let x = self.x(*at, size);
                beside(text(name, muted), x + 6.0, size.height - 20.0)
            }
            Note::Quiet(_) | Note::Range { .. } | Note::Trend { .. } => return None,
        };
        Some(placed.into())
    }

    /// Where the line from a value to its remark ends.
    fn remark(&self, series: usize, at: usize, size: Size) -> Option<Offset> {
        let value = self.chart.series.get(series)?.at(at);
        Some(Offset::new(
            self.x(at, size),
            (self.y(value, size) - 26.0).max(18.0),
        ))
    }
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    let theme = &scene.theme;
    let all = Rect::from_origin_size(Offset::ZERO, size);
    if let Some(pattern) = scene.chart.pattern {
        fill(canvas, all, pattern, 12.0, theme.border);
        let foot = Offset::new(0.0, size.height);
        let end = Offset::new(size.width, size.height);
        canvas.draw_line(foot, end, &stroke(theme.border, 1.0));
    } else {
        grid(canvas, size, scene.scale, theme.border);
    }
    for note in scene.chart.notes.iter() {
        beneath(scene, note, canvas, size);
    }
    if let Some(at) = scene.hovered {
        let x = scene.x(at, size);
        let line = stroke(theme.input, 1.0);
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &line);
    }
    for (place, series) in scene.chart.series.iter().enumerate() {
        line(scene, place, series, canvas, size);
    }
    for note in scene.chart.notes.iter() {
        above(scene, note, canvas, size);
    }
}

fn line(scene: &Scene, place: usize, series: &Series, canvas: &mut Canvas, size: Size) {
    let paint = stroke(color(&scene.theme, place), 2.0);
    let last = scene.chart.categories.len().saturating_sub(1);
    let known = scene.chart.known().saturating_sub(1);
    let points = scene.points(series, 0..=known, size);
    let path = trace(&points, scene.curve()).build();
    canvas.draw_path(Arc::new(path), &paint, FillRule::NonZero);
    if known < last {
        let expected = scene.points(series, known..=last, size);
        for [from, to] in dashes(&sampled(&expected, scene.curve()), 5.0, 6.0) {
            canvas.draw_line(from, to, &paint);
        }
        if let Some(end) = expected.last() {
            dot(scene, canvas, *end, color(&scene.theme, place));
        }
    }
    if let Some(at) = scene.hovered {
        for point in scene.points(series, at..=at, size) {
            dot(scene, canvas, point, color(&scene.theme, place));
        }
    }
}

fn dot(scene: &Scene, canvas: &mut Canvas, at: Offset, color: Color) {
    canvas.draw_circle(at, 5.0, &Paint::new().color(scene.theme.background));
    canvas.draw_circle(at, 3.5, &Paint::new().color(color));
}

/// What a note draws behind the lines.
fn beneath(scene: &Scene, note: &Note, canvas: &mut Canvas, size: Size) {
    let theme = &scene.theme;
    let muted = theme.muted_foreground;
    match note {
        Note::Values { from, to, .. } => {
            let (top, foot) = (scene.y(*to, size), scene.y(*from, size));
            let place = Rect::from_origin_size(
                Offset::new(0.0, top),
                Size::new(size.width, (foot - top).max(0.0)),
            );
            canvas.draw_rect(place, &Paint::new().color(fade(muted, 0.08)));
            fill(canvas, place, Pattern::Rising, 6.0, fade(muted, 0.14));
            for y in [top, foot] {
                let ends = [Offset::new(0.0, y), Offset::new(size.width, y)];
                for [from, to] in dashes(&ends, 4.0, 5.0) {
                    canvas.draw_line(from, to, &stroke(fade(muted, 0.6), 1.0));
                }
            }
        }
        Note::Span { from, to, .. } => {
            let place = scene.columns(*from, *to, size);
            canvas.draw_rect(place, &Paint::new().color(fade(muted, 0.1)));
        }
        Note::Quiet(places) => {
            for at in places {
                let place = scene.columns(*at, *at, size);
                fill(canvas, place, Pattern::Rising, 5.0, fade(muted, 0.25));
            }
        }
        Note::Deadline { at, .. } => {
            let last = scene.chart.categories.len().saturating_sub(1);
            let place = scene.columns(*at, last.max(*at), size);
            let red = theme.destructive;
            fill(canvas, place, Pattern::Rising, 6.0, fade(red, 0.28));
            let (top, foot) = (place.origin, Offset::new(place.origin.x, size.height));
            canvas.draw_line(top, foot, &stroke(red, 1.5));
        }
        Note::Range { least, most, .. } => {
            let last = scene.chart.categories.len().saturating_sub(1);
            let upper = scene.points(most, 0..=last, size);
            let mut lower = scene.points(least, 0..=last, size);
            lower.reverse();
            let mut outline = trace(&upper, scene.curve());
            if let Some(first) = lower.first() {
                outline.line_to(*first);
            }
            follow(&mut outline, &lower, scene.curve());
            outline.close();
            let paint = Paint::new().color(fade(color(theme, 0), 0.16));
            canvas.draw_path(Arc::new(outline.build()), &paint, FillRule::NonZero);
        }
        Note::Goal { value, .. } => {
            let y = scene.y(*value, size);
            let ends = [Offset::new(0.0, y), Offset::new(size.width, y)];
            for [from, to] in dashes(&ends, 5.0, 6.0) {
                canvas.draw_line(from, to, &stroke(theme.foreground, 1.0));
            }
        }
        Note::Trend { .. } | Note::Remark { .. } | Note::Event { .. } => {}
    }
}

/// What a note draws over the lines.
fn above(scene: &Scene, note: &Note, canvas: &mut Canvas, size: Size) {
    let theme = &scene.theme;
    match note {
        Note::Trend { series } => {
            let Some(values) = scene.chart.series.get(*series) else {
                return;
            };
            let last = scene.chart.categories.len().saturating_sub(1);
            let (start, slope) = trend(values, scene.chart.known());
            let ends = [0, last].map(|at| {
                let value = float(at).mul_add(slope, start);
                Offset::new(scene.x(at, size), scene.y(value, size))
            });
            canvas.save();
            let all = Rect::from_origin_size(Offset::ZERO, size);
            canvas.clip_rect(all, ClipOp::Intersect, true);
            for [from, to] in dashes(&ends, 6.0, 6.0) {
                let paint = stroke(fade(color(theme, *series), 0.7), 1.5);
                canvas.draw_line(from, to, &paint);
            }
            canvas.restore();
        }
        Note::Remark { series, at, .. } => {
            let point = scene.chart.series.get(*series);
            let point = point.map(|own| scene.y(own.at(*at), size));
            let Some((y, to)) = point.zip(scene.remark(*series, *at, size)) else {
                return;
            };
            let point = Offset::new(to.x, y);
            canvas.draw_line(point, to, &stroke(theme.foreground, 1.0));
            dot(scene, canvas, point, theme.foreground);
        }
        Note::Event { at, .. } => {
            let center = Offset::new(scene.x(*at, size), size.height - 12.0);
            canvas.draw_circle(center, 7.0, &Paint::new().color(theme.background));
            canvas.draw_circle(center, 6.0, &stroke(theme.muted_foreground, 1.5));
            canvas.draw_circle(center, 2.0, &Paint::new().color(theme.muted_foreground));
        }
        _ => {}
    }
}

impl From<AnnotatedChart> for Widget {
    fn from(value: AnnotatedChart) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
