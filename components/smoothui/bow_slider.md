# Bow slider

A slider whose rail is pulled like a string, which throws the marker.

```sh
cargo incular add smoothui/bow_slider
```

- Works with incular 0.1.6
- Also adds: drawing, letters, pressable, slider, theme

## Usage

```rust
use crate::ui::smoothui::bow_slider::BowSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    let slider = BowSlider::new("Distance", Signal::new(28.0));
    SizedBox::new().width(400.0).child(slider).into()
}
```

## ui/smoothui/bow_slider.rs

```rust
//! A slider whose rail is pulled like a string, which throws the marker.

use super::super::{
    drawing::{dashes, fade, filling, stroke},
    letters::run,
    pressable::Pressable,
    slider::Scale,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
    widgets::{HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::time::Duration;

const HEIGHT: f32 = 160.0;
/// Where the rail lies, and how far it is from the edges.
const BASE: f32 = 80.0;
const SIDE: f32 = 14.0;
/// How long the marker flies and the rail swings, in seconds.
const FLIGHT: f32 = 0.9;

/// Drag along the rail to slide. Drag away from it to bend it: a dotted arc
/// shows where the marker will land. The arrow keys work too. The value is a
/// signal you own.
#[derive(Clone)]
pub struct BowSlider {
    label: String,
    value: Signal<f64>,
    scale: Scale,
}

/// The rail, bent at a point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pull {
    marker: f32,
    hinge: f32,
    /// How far down the hinge is.
    sag: f32,
    /// Where the marker will land.
    goal: f32,
}

#[derive(Clone)]
struct Local {
    focus: FocusNode,
    held: Signal<Option<Pull>>,
    /// The last throw, and how many there were.
    thrown: Signal<(u32, Pull)>,
}

impl BowSlider {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(0.0, 100.0, 1.0),
        }
    }

    /// Defaults to 0 to 100, in steps of 1.
    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    fn place(&self, value: f64, width: f32) -> f32 {
        SIDE.mul_add(-2.0, width)
            .mul_add(self.scale.fraction(value), SIDE)
    }

    fn value_at(&self, place: f32, width: f32) -> f64 {
        let share = (place - SIDE) / SIDE.mul_add(-2.0, width).max(1.0);
        let share = f64::from(share.clamp(0.0, 1.0));
        let (min, max) = (self.scale.min(), self.scale.max());
        self.scale.snap((max - min).mul_add(share, min))
    }

    fn pull(&self, at: Offset, width: f32) -> Pull {
        let anchor = self.place(self.value.get_untracked(), width);
        let end = width - SIDE;
        let hinge = at.x.clamp(SIDE, end);
        let down = (at.y - BASE).clamp(-67.0, 67.0);
        // It has to be meant.
        let sag = (down.abs() - 7.0).max(0.0) * down.signum();
        let side = if hinge < anchor - 0.5 { -1.0 } else { 1.0 };
        let behind = (hinge - anchor).abs().min(51.0).min(sag.abs() * 0.76);
        let goal = (side * sag.abs()).mul_add(0.54, hinge).clamp(SIDE, end);
        Pull {
            marker: side.mul_add(-behind, hinge).clamp(SIDE, end),
            hinge,
            sag,
            goal: self.place(self.value_at(goal, width), width),
        }
    }

    fn rail(&self, local: &Local, theme: &Theme, width: f32) -> Widget {
        let colors = [theme.muted_foreground, theme.primary];
        let held = local.held.get();
        let (count, pull) = local.thrown.get();
        let rest = self.place(self.value.get(), width);
        if held.is_none() && count > 0 && (pull.goal - rest).abs() < 0.5 {
            let duration = Duration::from_secs_f32(FLIGHT);
            let flight = run(1.0, duration, move |phase| {
                filling(
                    (pull, phase, colors),
                    |&(pull, phase, colors), canvas, size| {
                        let (bent, marker) = flight(pull, phase * FLIGHT, size.width);
                        draw(bent, marker, false, colors, canvas, size);
                    },
                )
            });
            return KeyedSubtree::new(ValueKey::new(count), flight).into();
        }
        let still = Pull {
            marker: rest,
            hinge: rest,
            sag: 0.0,
            goal: rest,
        };
        let value = (held.unwrap_or(still), held.is_some(), colors);
        filling(value, |&(pull, held, colors), canvas, size| {
            let marker = Offset::new(pull.marker, height(pull, pull.marker, size.width));
            draw(pull, marker, held, colors, canvas, size);
        })
    }

    fn build(&self, local: &Local, text: TextDirection, width: f32) -> Widget {
        let value = self.value.get();
        let scale = self.scale;
        let (drawn, state) = (self.clone(), local.clone());
        let (keys, up, down) = (self.value.clone(), self.value.clone(), self.value.clone());
        let field = Pressable::new(self.label.clone(), move |theme, _| {
            SizedBox::new()
                .width(width)
                .height(HEIGHT)
                .child(drawn.rail(&state, theme, width))
                .into()
        })
        .focus_node(local.focus.clone())
        .on_key(move |event| {
            let next = scale.key(event.code, value, text);
            if let Some(next) = next {
                keys.set(next);
            }
            next.is_some()
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(scale.text(value))
                .numeric_range(scale.min(), scale.max())
                .numeric_value(value)
                .numeric_step(scale.step())
                .on_increase(move || {
                    up.set(scale.snap(value + scale.step()));
                })
                .on_decrease(move || {
                    down.set(scale.snap(value - scale.step()));
                })
        });
        let (own, focus, start) = (self.clone(), local.focus.clone(), local.held.clone());
        let (moving, moved) = (self.clone(), local.held.clone());
        let (ending, last) = (self.clone(), local.clone());
        let given_up = local.held.clone();
        GestureDetector::new(field)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |details| {
                focus.request_focus();
                start.set(Some(own.pull(details.local_position, width)));
            })
            .on_pan_update(move |details| {
                moved.set(Some(moving.pull(details.local_position, width)));
            })
            .on_pan_end(move |_| {
                if let Some(pull) = last.held.get_untracked() {
                    last.held.set(None);
                    last.thrown.update(|thrown| *thrown = (thrown.0 + 1, pull));
                    ending.value.set(ending.value_at(pull.goal, width));
                }
            })
            .on_pan_cancel(move || {
                given_up.set(None);
            })
            .into()
    }
}

/// How far down the rail is at `x`.
fn height(pull: Pull, x: f32, width: f32) -> f32 {
    let end = width - SIDE;
    let share = if x <= pull.hinge {
        (x - SIDE) / (pull.hinge - SIDE).max(1.0)
    } else {
        (end - x) / (end - pull.hinge).max(1.0)
    };
    pull.sag.mul_add(share.clamp(0.0, 1.0), BASE)
}

/// The rail and the marker, `time` seconds after they were let go.
fn flight(pull: Pull, time: f32, width: f32) -> (Pull, Offset) {
    let air = pull.sag.abs().mul_add(0.0016, 0.31);
    let swing = (-9.0 * time).exp() * (time * 38.0).cos();
    let bent = Pull {
        sag: pull.sag * swing,
        ..pull
    };
    let share = (time / air).min(1.0);
    let x = (pull.goal - pull.marker).mul_add(share, pull.marker);
    let from = height(pull, pull.marker, width);
    let to = height(bent, x, width);
    let lift = if share < 1.0 {
        let high = pull.sag.abs().mul_add(0.5, 4.0);
        high * 4.0 * share * (1.0 - share)
    } else {
        // It bounces twice, lower each time.
        let after = (time - air) * 9.0;
        let bounce = after.sin().abs() * 9.0 * (-after * 0.9).exp();
        bounce * (pull.sag.abs() / 60.0)
    };
    let foot = (to - from).mul_add(share, from);
    (bent, Offset::new(x, foot.min(to) - lift))
}

fn draw(
    pull: Pull,
    marker: Offset,
    held: bool,
    [quiet, strong]: [Color; 2],
    canvas: &mut Canvas,
    size: Size,
) {
    let end = size.width - SIDE;
    let hinge = Offset::new(pull.hinge, BASE + pull.sag);
    let (left, right) = (Offset::new(SIDE, BASE), Offset::new(end, BASE));
    let mut line = |points: &[Offset], paint: &Paint| {
        let mut path = PathBuilder::default();
        for (index, point) in points.iter().enumerate() {
            if index == 0 {
                path.move_to(*point);
            } else {
                path.line_to(*point);
            }
        }
        canvas.draw_path(path.build().into(), paint, FillRule::NonZero);
    };
    line(&[left, hinge, right], &stroke(fade(quiet, 0.6), 1.5));
    let foot = Offset::new(marker.x, height(pull, marker.x, size.width));
    if foot.x <= hinge.x {
        line(&[left, foot], &stroke(strong, 2.5));
    } else {
        line(&[left, hinge, foot], &stroke(strong, 2.5));
    }
    for dot in [left, right] {
        canvas.draw_circle(dot, 2.0, &Paint::new().color(quiet));
    }
    if held && pull.sag.abs() > 1.0 {
        let seen = (pull.sag.abs() / 23.0).min(1.0);
        let high = foot.y.min(BASE) - pull.sag.abs().mul_add(0.9, 20.0);
        let arc = (0..=24_u8).map(|part| {
            let share = f32::from(part) / 24.0;
            let (rest, both) = (1.0 - share, 2.0 * share * (1.0 - share));
            let x = (pull.goal - foot.x).mul_add(share, foot.x);
            let y = foot.y.mul_add(rest * rest, high * both);
            Offset::new(x, BASE.mul_add(share * share, y).max(3.0))
        });
        let arc: Vec<Offset> = arc.collect();
        for [from, to] in dashes(&arc, 2.0, 4.0) {
            canvas.draw_line(from, to, &stroke(fade(strong, seen), 1.5));
        }
        let goal = Offset::new(pull.goal, BASE);
        canvas.draw_circle(goal, 8.0, &stroke(fade(strong, seen), 1.3));
        canvas.draw_circle(hinge, 3.0, &Paint::new().color(fade(quiet, seen)));
    }
    canvas.draw_circle(marker, 7.0, &Paint::new().color(strong));
}

impl From<BowSlider> for Widget {
    fn from(value: BowSlider) -> Self {
        Self::with_mounted_value(
            || Local {
                focus: FocusNode::new(),
                held: Signal::new(None),
                thrown: Signal::new((0, Pull::default())),
            },
            move |local, context| {
                let text = Directionality::maybe_of(context).unwrap_or_default();
                let (value, local) = (value.clone(), local.clone());
                LayoutBuilder::new(move |_, room| value.build(&local, text, room.max_width()))
                    .into()
            },
        )
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
