# Caffeine trace

How much coffee is still at work, over a day of cups that can be moved.

```sh
cargo incular add smoothui/caffeine_trace
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, theme

## Usage

```rust
use crate::ui::smoothui::caffeine_trace::{CaffeineTrace, Cup};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cups = Signal::new(vec![
        Cup::new("Espresso", 65.0, 7.5),
        Cup::new("Filter", 120.0, 11.0),
        Cup::new("Mate", 80.0, 16.0),
    ]);
    SizedBox::new()
        .width(420.0)
        .child(CaffeineTrace::new(cups))
        .into()
}
```

## ui/smoothui/caffeine_trace.rs

```rust
//! How much coffee is still at work, over a day of cups that can be moved.

use super::super::{
    drawing::{fade, filling, stroke},
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
    widgets::HitTestBehavior,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The day starts and ends at these hours; the end is in the next one.
const FIRST: f32 = 6.0;
const LAST: f32 = 30.0;
/// The hours until half of it is gone.
const HALF_LIFE: f32 = 5.0;
const HEIGHT: f32 = 140.0;
/// How far one key press moves a cup, in hours.
const STEP: f32 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct Cup {
    pub name: String,
    /// In milligrams.
    pub caffeine: f32,
    /// From 6 in the morning to 30, which is 6 the next morning.
    pub hour: f32,
}

impl Cup {
    #[must_use]
    pub fn new(name: impl Into<String>, caffeine: f32, hour: f32) -> Self {
        Self {
            name: name.into(),
            caffeine,
            hour: hour.clamp(FIRST, LAST),
        }
    }
}

/// How much of `cups` is left at `hour`, in milligrams.
#[must_use]
pub fn left_at(cups: &[Cup], hour: f32) -> f32 {
    let left = cups.iter().filter(|cup| cup.hour <= hour).map(|cup| {
        let since = hour - cup.hour;
        // It takes some minutes to arrive.
        let arrived = 1.0 - (-since * 4.0).exp();
        cup.caffeine * arrived * 0.5_f32.powf(since / HALF_LIFE)
    });
    left.sum()
}

/// The cups are a signal you own; people drag them, or move them with the
/// arrow keys. It is as wide as its parent.
#[derive(Clone)]
pub struct CaffeineTrace {
    cups: Signal<Vec<Cup>>,
    bedtime: f32,
}

#[derive(Clone, Default)]
struct Local {
    /// Where a drag began, and the hour of the cup then.
    start: Rc<Cell<(f32, f32)>>,
    /// Of each cup.
    focus: Rc<RefCell<Vec<FocusNode>>>,
}

impl Local {
    fn focus(&self, index: usize) -> FocusNode {
        let mut nodes = self.focus.borrow_mut();
        while nodes.len() <= index {
            nodes.push(FocusNode::default());
        }
        nodes[index].clone()
    }
}

impl CaffeineTrace {
    #[must_use]
    pub const fn new(cups: Signal<Vec<Cup>>) -> Self {
        Self {
            cups,
            bedtime: 23.0,
        }
    }

    /// The hour to say how much is left at. Defaults to 23.
    #[must_use]
    pub const fn bedtime(mut self, hour: f32) -> Self {
        self.bedtime = hour;
        self
    }

    fn cup(&self, local: &Local, (index, cup): (usize, &Cup), width: f32) -> Widget {
        const SIDE: f32 = 32.0;
        let (name, hour) = (cup.name.clone(), cup.hour);
        let put = {
            let cups = self.cups.clone();
            Rc::new(move |hour: f32| {
                let hour = (hour / STEP).round() * STEP;
                cups.update(|cups| {
                    if let Some(cup) = cups.get_mut(index) {
                        cup.hour = hour.clamp(FIRST, LAST);
                    }
                });
            })
        };
        let focus = local.focus(index);
        let letter: String = name.chars().take(1).collect();
        let keys = put.clone();
        let chip = Pressable::new(name, move |theme, state| {
            let edge = if state.hovered {
                theme.foreground
            } else {
                theme.input
            };
            Container::new()
                .width(SIDE)
                .height(SIDE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, edge))
                        .border_radius(BorderRadius::circular(SIDE / 2.0)),
                )
                .child(Text::new(letter.clone()).style(Theme::label(theme.card_foreground)))
                .into()
        })
        .radius(SIDE / 2.0)
        .focus_node(focus.clone())
        .on_key(move |event| {
            let next = match event.code {
                Code::ArrowRight | Code::ArrowUp => hour + STEP,
                Code::ArrowLeft | Code::ArrowDown => hour - STEP,
                _ => return false,
            };
            keys(next);
            true
        })
        .semantics(move |semantics| semantics.role(SemanticRole::Slider).value(clock(hour)));
        let share = (hour - FIRST) / (LAST - FIRST);
        let left = share * (width - SIDE);
        let per_hour = (width - SIDE) / (LAST - FIRST);
        let (start, moved) = (local.start.clone(), local.start.clone());
        let chip = GestureDetector::new(chip)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |details| {
                focus.request_focus();
                start.set((details.global_position.x, hour));
            })
            .on_pan_update(move |details| {
                let (from, hour) = moved.get();
                put((details.global_position.x - from).mul_add(per_hour.recip(), hour));
            });
        Positioned::new(chip).left(left).top(0.0).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let cups = self.cups.get();
        let sleep = left_at(&cups, self.bedtime);
        let say = format!("{sleep:.0} mg left at {}", clock(self.bedtime));
        let say = Text::new(say).style(Theme::label(theme.foreground));
        let all: f32 = cups.iter().map(|cup| cup.caffeine).sum();
        let most = all.max(1.0);
        let value = Trace {
            cups: cups.clone(),
            bedtime: self.bedtime,
            most,
            colors: [hex(0xb4_53_09), theme.border, theme.muted_foreground],
        };
        let chart = SizedBox::new()
            .width(f32::INFINITY)
            .height(HEIGHT)
            .child(filling(value, draw));
        let (own, local) = (self.clone(), local.clone());
        let row = LayoutBuilder::new(move |_, room| {
            let width = room.max_width();
            let cups = cups.iter().enumerate();
            let cups = cups.map(|cup| own.cup(&local, cup, width));
            SizedBox::new()
                .width(width)
                .height(32.0)
                .child(Stack::new(cups))
                .into()
        });
        let hours = [6.0, 12.0, 18.0, 24.0, 30.0]
            .map(|hour| Text::new(clock(hour)).style(Theme::small(theme.muted_foreground)));
        let hours = Row::new(hours).main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Column::new([
            Widget::from(Semantics::new(say).live_region(true)),
            SizedBox::new().height(8.0).into(),
            chart.into(),
            row.into(),
            SizedBox::new().height(6.0).into(),
            hours.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    }
}

#[derive(PartialEq)]
struct Trace {
    cups: Vec<Cup>,
    bedtime: f32,
    most: f32,
    /// Of the curve, the lines and the bedtime.
    colors: [Color; 3],
}

fn draw(trace: &Trace, canvas: &mut Canvas, size: Size) {
    let [ink, line, quiet] = trace.colors;
    // The middles of the chips under it are where its ends are.
    let (left, wide) = (16.0, size.width - 32.0);
    let x = |hour: f32| wide.mul_add((hour - FIRST) / (LAST - FIRST), left);
    let y = |left: f32| (size.height - 12.0).mul_add(1.0 - left / trace.most, 10.0);
    for hour in [6.0, 12.0, 18.0, 24.0, 30.0] {
        let paint = stroke(line, 1.0);
        canvas.draw_line(
            Offset::new(x(hour), 0.0),
            Offset::new(x(hour), size.height),
            &paint,
        );
    }
    let points = (0..=240_u8).map(|part| {
        let hour = (LAST - FIRST).mul_add(f32::from(part) / 240.0, FIRST);
        Offset::new(x(hour), y(left_at(&trace.cups, hour)))
    });
    let points: Vec<Offset> = points.collect();
    let foot = y(0.0);
    let mut area = PathBuilder::default();
    area.move_to(Offset::new(left, foot));
    let mut curve = PathBuilder::default();
    for (index, point) in points.iter().enumerate() {
        area.line_to(*point);
        if index == 0 {
            curve.move_to(*point);
        } else {
            curve.line_to(*point);
        }
    }
    area.line_to(Offset::new(left + wide, foot));
    let colors = [fade(ink, 0.4), fade(ink, 0.03)];
    let shade = GradientStops::even(&colors);
    let shade = LinearGradient::new(Offset::ZERO, Offset::new(0.0, foot), shade);
    let fill = Paint::new().shader(shade);
    canvas.draw_path(area.build().into(), &fill, FillRule::NonZero);
    canvas.draw_path(curve.build().into(), &stroke(ink, 2.0), FillRule::NonZero);
    let night = x(trace.bedtime);
    let paint = stroke(quiet, 1.0);
    canvas.draw_line(Offset::new(night, 0.0), Offset::new(night, foot), &paint);
    let at = Offset::new(night, y(left_at(&trace.cups, trace.bedtime)));
    canvas.draw_circle(at, 5.0, &Paint::new().color(ink));
}

/// Such as `06:15`.
fn clock(hour: f32) -> String {
    let quarters = (0..=200_u16).find(|quarter| f32::from(*quarter) >= hour.mul_add(4.0, -0.01));
    let quarters = quarters.unwrap_or(0);
    format!("{:02}:{:02}", quarters / 4 % 24, quarters % 4 * 15)
}

impl From<CaffeineTrace> for Widget {
    fn from(value: CaffeineTrace) -> Self {
        Self::with_mounted_value(Local::default, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
