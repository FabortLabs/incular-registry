# Dotted rings

How far several goals are, as rings of dots.

```sh
cargo incular add evilcharts/dotted_rings
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, motion, theme

## Usage

```rust
use crate::ui::evilcharts::dotted_rings::DottedRings;
use incular::prelude::*;

pub fn preview() -> Widget {
    let goals = [("Move", 0.82), ("Exercise", 0.64), ("Stand", 0.45)];
    DottedRings::new("Goals of today", goals)
        .center("82%", "of the way")
        .into()
}
```

## ui/evilcharts/dotted_rings.rs

```rust
//! How far several goals are, as rings of dots.

use super::{
    super::{
        drawing::{center, drawing, fade},
        motion::glide,
        theme::Theme,
    },
    chart::{color, float},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// The first goal is the outer ring. Keep it to a few.
#[derive(Clone, Debug)]
pub struct DottedRings {
    label: String,
    goals: Rc<[(String, f32)]>,
    size: f32,
    center: Option<(String, String)>,
}

impl DottedRings {
    /// Each goal has a name and how much of it is done, from 0 to 1.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        goals: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let goals = goals.into_iter();
        Self {
            label: label.into(),
            goals: goals
                .map(|(name, done)| (name.into(), done.clamp(0.0, 1.0)))
                .collect(),
            size: 200.0,
            center: None,
        }
    }

    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// A figure in the middle and what it is.
    #[must_use]
    pub fn center(mut self, value: impl Into<String>, caption: impl Into<String>) -> Self {
        self.center = Some((value.into(), caption.into()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let goals = self.goals.iter().enumerate();
        let goals: Rc<[(f32, Color)]> = goals
            .map(|(index, (_, done))| (*done, color(theme, index)))
            .collect();
        let (size, rest) = (self.size, theme.border);
        let rings = glide(0.0, 1.0, Duration::from_millis(900), move |grown| {
            let rings = Rings {
                goals: goals.clone(),
                rest,
                grown,
            };
            drawing(Size::new(size, size), rings, draw)
        });
        let mut layers = vec![rings];
        layers.extend(self.center.as_ref().map(|(value, caption)| {
            Column::new([
                Text::new(value.clone()).style(Theme::title(theme.foreground).font_size(24.0)),
                Text::new(caption.clone()).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .into()
        }));
        let entries: Vec<(String, String)> = self
            .goals
            .iter()
            .map(|(name, done)| (name.clone(), format!("{}%", (done * 100.0).round())))
            .collect();
        let told: Vec<String> = entries
            .iter()
            .map(|(name, done)| format!("{name} {done}"))
            .collect();
        let entries = entries.into_iter().map(|(name, done)| (name, Some(done)));
        let chart = Column::new([
            Stack::new(layers).alignment(Alignment::CENTER).into(),
            super::chart::legend(theme, entries),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(told.join("; "))
            .into()
    }
}

#[derive(PartialEq)]
struct Rings {
    goals: Rc<[(f32, Color)]>,
    rest: Color,
    grown: f32,
}

fn draw(rings: &Rings, canvas: &mut Canvas, size: Size) {
    const DOT: f32 = 2.5;
    const RINGS: f32 = 15.0;
    let middle = center(size);
    for (index, (done, color)) in rings.goals.iter().enumerate() {
        let radius = float(index).mul_add(-RINGS, size.width / 2.0 - DOT);
        if radius < RINGS {
            break;
        }
        let around = (radius * TAU / (DOT * 3.2)).round();
        let step = TAU / around;
        for dot in (0..720).map(float).take_while(|dot| *dot < around) {
            let angle = dot.mul_add(step, -TAU / 4.0);
            let at = Offset::new(
                angle.cos().mul_add(radius, middle.x),
                angle.sin().mul_add(radius, middle.y),
            );
            // The last dot is there in part.
            let there = (done * rings.grown).mul_add(around, -dot).clamp(0.0, 1.0);
            canvas.draw_circle(at, DOT * 0.7, &Paint::new().color(rings.rest));
            if there > 0.0 {
                canvas.draw_circle(at, DOT, &Paint::new().color(fade(*color, there)));
            }
        }
    }
}

impl From<DottedRings> for Widget {
    fn from(value: DottedRings) -> Self {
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
