//! A dial with a needle, over zones from good to bad.

use super::super::{
    drawing::{drawing, square, stroke},
    evilcharts::chart::number,
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{f32::consts::PI, ops::RangeInclusive, rc::Rc, sync::Arc, time::Duration};

/// A part of the dial, which goes from where the last one ends to `until`.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub until: f32,
    pub color: Color,
    /// Said together with the value, such as "too fast".
    pub name: String,
}

impl Zone {
    #[must_use]
    pub fn new(until: f32, color: Color, name: impl Into<String>) -> Self {
        Self {
            until,
            color,
            name: name.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct NeedleGauge {
    label: String,
    value: f32,
    range: RangeInclusive<f32>,
    unit: String,
    zones: Rc<[Zone]>,
    steps: u8,
    size: f32,
}

impl NeedleGauge {
    /// `value` is kept within `range`.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f32, range: RangeInclusive<f32>) -> Self {
        let (least, most) = (*range.start(), range.end().max(*range.start()));
        Self {
            label: label.into(),
            value: if value.is_finite() {
                value.max(least).min(most)
            } else {
                least
            },
            range: least..=most,
            unit: String::new(),
            zones: Rc::new([]),
            steps: 4,
            size: 240.0,
        }
    }

    /// What follows the value, such as " km/h".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// From the lowest to the highest. Without any the dial fills up to the
    /// needle.
    #[must_use]
    pub fn zones(mut self, zones: impl IntoIterator<Item = Zone>) -> Self {
        self.zones = zones.into_iter().collect();
        self
    }

    /// How many parts the numbers around the dial divide it into. Defaults
    /// to 4.
    #[must_use]
    pub fn steps(mut self, steps: u8) -> Self {
        self.steps = steps.max(1);
        self
    }

    /// The width. Defaults to 240.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn share(&self, value: f32) -> f32 {
        let (least, most) = (*self.range.start(), *self.range.end());
        ((value - least) / (most - least).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let size = Size::new(self.size, self.size * 0.82);
        let zones = self.zones.iter();
        let zones: Rc<[(f32, Color)]> = zones
            .map(|zone| (self.share(zone.until), zone.color))
            .collect();
        let (steps, colors) = (self.steps, [theme.foreground, theme.border, theme.primary]);
        let share = self.share(self.value);
        let dial = glide(0.0, share, Duration::from_millis(900), move |share| {
            let dial = Dial {
                share,
                steps,
                zones: zones.clone(),
                colors,
            };
            drawing(size, dial, draw)
        });
        let small = Theme::small(theme.muted_foreground);
        let marks = (0..=steps).map(|step| {
            let part = f32::from(step) / f32::from(steps);
            let (least, most) = (*self.range.start(), *self.range.end());
            let at = point(part, self.size * 0.3, size);
            let text = Text::new(number((most - least).mul_add(part, least)))
                .style(small.clone())
                .align(TextAlign::Center);
            Positioned::new(text)
                .left(at.x - 24.0)
                .width(48.0)
                .top(at.y - 9.0)
                .into()
        });
        let value = format!("{}{}", number(self.value), self.unit);
        let zone = self.zones.iter().find(|zone| self.value <= zone.until);
        let said = zone.map_or_else(|| value.clone(), |zone| format!("{value}, {}", zone.name));
        let text = Column::new([
            Text::new(value).style(Theme::title(theme.foreground).font_size(self.size * 0.1)),
            Text::new(self.label.clone()).style(small.clone()),
        ])
        .main_axis_size(MainAxisSize::Min);
        let text = Positioned::new(Center::new(text))
            .left(0.0)
            .right(0.0)
            .bottom(0.0);
        let layers = std::iter::once(dial).chain(marks).chain([text.into()]);
        let dial = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(Stack::new(layers.collect::<Vec<Widget>>()));
        Semantics::new(ExcludeSemantics::new(dial))
            .role(SemanticRole::Meter)
            .label(self.label.clone())
            .value(said)
            .numeric_range((*self.range.start()).into(), (*self.range.end()).into())
            .numeric_value(self.value.into())
            .into()
    }
}

/// The dial runs from lower left to lower right.
const START: f32 = PI * 0.85;
const SWEEP: f32 = PI * 1.3;

/// What is at a part of the dial, `reach` from its middle.
fn point(part: f32, reach: f32, size: Size) -> Offset {
    let (sin, cos) = part.mul_add(SWEEP, START).sin_cos();
    let middle = size.width / 2.0;
    Offset::new(cos.mul_add(reach, middle), sin.mul_add(reach, middle))
}

#[derive(PartialEq)]
struct Dial {
    share: f32,
    steps: u8,
    zones: Rc<[(f32, Color)]>,
    /// Of the needle, of the empty dial, and of the filled one.
    colors: [Color; 3],
}

fn draw(dial: &Dial, canvas: &mut Canvas, size: Size) {
    let [ink, rest, full] = dial.colors;
    let middle = Offset::new(size.width / 2.0, size.width / 2.0);
    let thick = size.width * 0.05;
    let radius = middle.x - thick / 2.0;
    let mut arc = |from: f32, to: f32, color: Color| {
        let paint = Paint::new().color(color).stroke().stroke_width(thick);
        let start = from.mul_add(SWEEP, START);
        canvas.draw_arc(
            square(middle, radius),
            start,
            (to - from) * SWEEP,
            false,
            &paint,
        );
    };
    if dial.zones.is_empty() {
        arc(0.0, 1.0, rest);
        arc(0.0, dial.share, full);
    }
    let mut from = 0.0;
    for (until, color) in dial.zones.iter() {
        let gap = if *until < 1.0 { 0.006 } else { 0.0 };
        arc(from, (until - gap).max(from), *color);
        from = *until;
    }
    // Four short lines between two long ones.
    let count = u16::from(dial.steps) * 5;
    for tick in 0..=count {
        let part = f32::from(tick) / f32::from(count);
        let long = tick % 5 == 0;
        let outer = thick.mul_add(-1.5, middle.x);
        let inner = outer
            - if long {
                size.width * 0.04
            } else {
                size.width * 0.02
            };
        let paint = stroke(if long { ink } else { rest }, 1.5);
        canvas.draw_line(point(part, outer, size), point(part, inner, size), &paint);
    }
    let base = size.width * 0.022;
    let tip = point(dial.share, thick.mul_add(-1.6, middle.x), size);
    let (sin, cos) = dial.share.mul_add(SWEEP, START).sin_cos();
    let beside = |way: f32| {
        Offset::new(
            (sin * base).mul_add(way, middle.x),
            (cos * base).mul_add(-way, middle.y),
        )
    };
    let mut needle = Path::builder();
    needle.add_polygon(&[beside(1.0), tip, beside(-1.0)], true);
    let paint = Paint::new().color(ink);
    canvas.draw_path(Arc::new(needle.build()), &paint, FillRule::NonZero);
    canvas.draw_circle(middle, base * 1.6, &paint);
}

impl From<NeedleGauge> for Widget {
    fn from(value: NeedleGauge) -> Self {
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
