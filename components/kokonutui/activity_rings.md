# Activity rings

Rings that fill up with what was done, and go round again past the goal.

```sh
cargo incular add kokonutui/activity_rings
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{
    kokonutui::activity_rings::{Activity, ActivityRings},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    today().into()
}

fn today() -> ActivityRings {
    let activities = [
        Activity::new(
            "Move",
            479.0,
            800.0,
            "kcal",
            [hex(0x00ff_2d55), hex(0x00ff_6b8b)],
        ),
        Activity::new(
            "Exercise",
            42.0,
            30.0,
            "min",
            [hex(0x0084_cc16), hex(0x00be_f264)],
        ),
        Activity::new(
            "Stand",
            9.0,
            12.0,
            "h",
            [hex(0x0006_b6d4), hex(0x0067_e8f9)],
        ),
    ];
    ActivityRings::new("Activity today", activities)
}
```

## Examples

### Without the numbers

```rust
use crate::ui::{
    kokonutui::activity_rings::{Activity, ActivityRings},
    theme::hex,
};
use incular::prelude::*;

pub fn bare() -> Widget {
    today().size(96.0).bare().into()
}

fn today() -> ActivityRings {
    let activities = [
        Activity::new(
            "Move",
            479.0,
            800.0,
            "kcal",
            [hex(0x00ff_2d55), hex(0x00ff_6b8b)],
        ),
        Activity::new(
            "Exercise",
            42.0,
            30.0,
            "min",
            [hex(0x0084_cc16), hex(0x00be_f264)],
        ),
        Activity::new(
            "Stand",
            9.0,
            12.0,
            "h",
            [hex(0x0006_b6d4), hex(0x0067_e8f9)],
        ),
    ];
    ActivityRings::new("Activity today", activities)
}
```

## ui/kokonutui/activity_rings.rs

```rust
//! Rings that fill up with what was done, and go round again past the goal.

use super::super::{
    drawing::{center, drawing, fade, square, stroke},
    motion::glide,
    theme::Theme,
};
use incular::{core::Lerp, prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// One ring: something to do every day.
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    name: String,
    unit: String,
    done: f32,
    goal: f32,
    colors: [Color; 2],
}

impl Activity {
    /// The ring goes from the first of the `colors` to the second.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        done: f32,
        goal: f32,
        unit: impl Into<String>,
        colors: [Color; 2],
    ) -> Self {
        Self {
            name: name.into(),
            unit: unit.into(),
            done,
            goal,
            colors,
        }
    }

    fn share(&self) -> f32 {
        (self.done / self.goal.max(f32::EPSILON)).clamp(0.0, 3.0)
    }
}

/// The first activity has the largest ring.
#[derive(Clone)]
pub struct ActivityRings {
    label: String,
    activities: Rc<[Activity]>,
    size: f32,
    legend: bool,
}

impl ActivityRings {
    #[must_use]
    pub fn new(label: impl Into<String>, activities: impl IntoIterator<Item = Activity>) -> Self {
        Self {
            label: label.into(),
            activities: activities.into_iter().collect(),
            size: 180.0,
            legend: true,
        }
    }

    /// Defaults to 180.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Without the numbers beside the rings.
    #[must_use]
    pub const fn bare(mut self) -> Self {
        self.legend = false;
        self
    }

    fn numbers(&self, theme: &Theme) -> Widget {
        let rows = self.activities.iter().map(|activity| {
            let name = Text::new(activity.name.clone()).style(Theme::small(theme.muted_foreground));
            let done = Text::new(format!(
                "{}/{} {}",
                activity.done, activity.goal, activity.unit
            ))
            .style(Theme::title(theme.foreground).font_size(20.0));
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(activity.colors[0])
                    .border_radius(BorderRadius::circular(4.0)),
            );
            let name = Row::new([Widget::from(dot), name.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            Column::new([Widget::from(name), done.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rings = |full: f32| {
            let rings = self.activities.iter();
            let rings = rings.map(|one| (one.share() * full, one.colors));
            Rings {
                rings: rings.collect(),
                ground: theme.background,
            }
        };
        let side = Size::new(self.size, self.size);
        let rings = glide(rings(0.0), rings(1.0), Duration::from_millis(1200), {
            move |rings| drawing(side, rings, draw)
        });
        let mut parts = vec![rings];
        if self.legend {
            parts.push(self.numbers(theme));
        }
        let parts = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0);
        let told = self.activities.iter().map(|one| {
            let percent = (one.share() * 100.0).round();
            format!(
                "{}: {} of {} {}, {percent}%",
                one.name, one.done, one.goal, one.unit
            )
        });
        let told: Vec<String> = told.collect();
        Semantics::new(ExcludeSemantics::new(parts))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(told.join("; "))
            .into()
    }
}

/// How far round each ring is, in turns, and its colors.
#[derive(Clone, Debug, PartialEq)]
struct Rings {
    rings: Vec<(f32, [Color; 2])>,
    ground: Color,
}

impl Lerp for Rings {
    fn lerp(&self, end: &Self, t: f32) -> Self {
        let rings = end.rings.iter().enumerate().map(|(place, (to, colors))| {
            let from = self.rings.get(place).map_or(0.0, |(share, _)| *share);
            ((to - from).mul_add(t, from), *colors)
        });
        Self {
            rings: rings.collect(),
            ground: end.ground,
        }
    }
}

fn draw(rings: &Rings, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let width = size.width * 0.085;
    let mut radius = (size.width - width) / 2.0;
    for (share, [from, to]) in &rings.rings {
        let track = stroke(fade(*from, 0.18), width);
        canvas.draw_oval(square(middle, radius), &track);
        let at = |turn: f32| {
            let (sin, cos) = (turn.mul_add(TAU, -TAU / 4.0)).sin_cos();
            Offset::new(cos.mul_add(radius, middle.x), sin.mul_add(radius, middle.y))
        };
        if *share > 0.0 {
            // Many short pieces, each in its own color.
            const PIECES: u8 = 72;
            // A whole turn below the end is enough.
            let start = (share - 1.0).max(0.0);
            let length = share - start;
            let color = |turn: f32| from.lerp_unclamped(*to, turn / share);
            canvas.draw_circle(at(start), width / 2.0, &Paint::new().color(color(start)));
            for piece in 0..PIECES {
                let part =
                    |piece: u8| (f32::from(piece) / f32::from(PIECES)).mul_add(length, start);
                let (one, other) = (part(piece), part(piece + 1));
                let paint = Paint::new()
                    .color(color(other))
                    .stroke()
                    .stroke_width(width);
                let sweep = (other - one).mul_add(TAU, 0.012);
                let angle = one.mul_add(TAU, -TAU / 4.0);
                canvas.draw_arc(square(middle, radius), angle, sweep, false, &paint);
            }
            let tip = at(*share);
            if *share > 0.9 {
                // Its shadow falls on what it goes over.
                let (sin, cos) = (share * TAU).sin_cos();
                let ahead = Offset::new(
                    cos.mul_add(width * 0.16, tip.x),
                    sin.mul_add(width * 0.16, tip.y),
                );
                let shade = Paint::new().color(fade(rings.ground, 0.35));
                canvas.draw_circle(ahead, width / 2.0, &shade);
            }
            canvas.draw_circle(tip, width / 2.0, &Paint::new().color(*to));
        }
        radius = width.mul_add(-1.15, radius);
    }
}

impl From<ActivityRings> for Widget {
    fn from(value: ActivityRings) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
