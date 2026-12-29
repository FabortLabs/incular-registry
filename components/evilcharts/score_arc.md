# Score arc

A score on an arc of bands, from poor to excellent.

```sh
cargo incular add evilcharts/score_arc
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::evilcharts::score_arc::ScoreArc;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bands = [
        (580.0, "Poor"),
        (670.0, "Fair"),
        (740.0, "Good"),
        (800.0, "Very good"),
        (850.0, "Excellent"),
    ];
    ScoreArc::new("Credit score", 762.0, bands)
        .low(300.0)
        .into()
}
```

## ui/evilcharts/score_arc.rs

```rust
//! A score on an arc of bands, from poor to excellent.

use super::{
    super::{
        drawing::{drawing, square},
        motion::glide,
        theme::{Theme, hex},
    },
    chart::number,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::PI, rc::Rc, time::Duration};

/// The bands are equally wide on the arc, however far apart their ends are.
#[derive(Clone, Debug)]
pub struct ScoreArc {
    label: String,
    score: f32,
    low: f32,
    bands: Rc<[(f32, String)]>,
    width: f32,
}

impl ScoreArc {
    /// `bands` are where each one ends and its name, from the lowest, which
    /// starts at 0.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        score: f32,
        bands: impl IntoIterator<Item = (f32, impl Into<String>)>,
    ) -> Self {
        let bands = bands.into_iter();
        Self {
            label: label.into(),
            score,
            low: 0.0,
            bands: bands.map(|(end, name)| (end, name.into())).collect(),
            width: 260.0,
        }
    }

    /// Where the lowest band starts.
    #[must_use]
    pub const fn low(mut self, low: f32) -> Self {
        self.low = low;
        self
    }

    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The band of the score and how far it is along the arc, from 0 to 1.
    fn place(&self) -> (usize, f32) {
        let count = f32::from(u8::try_from(self.bands.len()).unwrap_or(u8::MAX).max(1));
        let mut start = self.low;
        let mut before = 0.0_f32;
        for (index, (end, _)) in self.bands.iter().enumerate() {
            if self.score <= *end || index + 1 == self.bands.len() {
                let within = (self.score - start) / (end - start).max(f32::EPSILON);
                return (index, (before + within.clamp(0.0, 1.0)) / count);
            }
            start = *end;
            before += 1.0;
        }
        (0, 0.0)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (band, share) = self.place();
        let count = self.bands.len();
        let size = Size::new(self.width, self.width / 2.0 + 8.0);
        let (rest, ink) = (theme.muted, theme.foreground);
        let arc = glide(0.0, share, Duration::from_millis(900), move |share| {
            let arc = Arc {
                count,
                share,
                rest,
                ink,
            };
            drawing(size, arc, draw)
        });
        let name = self.bands.get(band).map_or("", |(_, name)| name.as_str());
        let score = number(self.score);
        let middle = Column::new([
            Text::new(score.clone()).style(
                Theme::title(theme.foreground)
                    .font_size(40.0)
                    .line_height(Some(1.1)),
            ),
            Text::new(name).style(Theme::label(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let ends = [
            self.low,
            self.bands.last().map_or(self.low, |(end, _)| *end),
        ];
        let ends =
            ends.map(|end| Text::new(number(end)).style(Theme::small(theme.muted_foreground)));
        let ends = Row::new(ends).main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let arc = Stack::new([
            arc,
            Positioned::new(Center::new(middle))
                .left(0.0)
                .right(0.0)
                .bottom(0.0)
                .into(),
        ]);
        let chart = Column::new([Widget::from(arc), ends.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        let chart = SizedBox::new().width(self.width).child(chart);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(format!("{score}, {name}"))
            .into()
    }
}

#[derive(PartialEq)]
struct Arc {
    count: usize,
    share: f32,
    rest: Color,
    ink: Color,
}

/// From poor to excellent.
fn tone(share: f32) -> Color {
    let stops = [0xdc_26_26, 0xf5_9e_0b, 0x0084_cc16, 0x16_a3_4a].map(hex);
    let at = share.clamp(0.0, 1.0) * 3.0;
    if at < 1.0 {
        stops[0].lerp_unclamped(stops[1], at)
    } else if at < 2.0 {
        stops[1].lerp_unclamped(stops[2], at - 1.0)
    } else {
        stops[2].lerp_unclamped(stops[3], at - 2.0)
    }
}

fn draw(arc: &Arc, canvas: &mut Canvas, size: Size) {
    const THICK: f32 = 14.0;
    let radius = (size.width - THICK) / 2.0 - 2.0;
    let middle = Offset::new(size.width / 2.0, size.width / 2.0);
    let count = f32::from(u8::try_from(arc.count).unwrap_or(u8::MAX).max(1));
    let sweep = PI / count;
    let gap = 3.0 / radius;
    let area = square(middle, radius);
    let mut place = 0.0;
    for _ in 0..arc.count {
        let start = f32::mul_add(place, sweep, PI);
        let paint = |color| Paint::new().color(color).stroke().stroke_width(THICK);
        canvas.draw_arc(area, start, sweep - gap, false, &paint(arc.rest));
        let filled = arc.share.mul_add(count, -place).clamp(0.0, 1.0);
        if filled > 0.0 {
            let color = tone(place / (count - 1.0).max(1.0));
            canvas.draw_arc(area, start, (sweep - gap) * filled, false, &paint(color));
        }
        place += 1.0;
    }
    let angle = arc.share.mul_add(PI, PI);
    let at = |radius: f32| {
        Offset::new(
            angle.cos().mul_add(radius, middle.x),
            angle.sin().mul_add(radius, middle.y),
        )
    };
    let needle = super::super::drawing::stroke(arc.ink, 3.0);
    canvas.draw_line(
        at(radius - THICK / 2.0 - 1.0),
        at(radius + THICK / 2.0 + 1.0),
        &needle,
    );
}

impl From<ScoreArc> for Widget {
    fn from(value: ScoreArc) -> Self {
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
