# Liquid slider

A glass that is filled by dragging, and whose water sloshes.

```sh
cargo incular add kokonutui/liquid_slider
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, slider, theme, timer

## Usage

```rust
use crate::ui::{kokonutui::liquid_slider::LiquidSlider, slider::Scale};
use incular::prelude::*;

pub fn preview() -> Widget {
    LiquidSlider::new(
        "Water today",
        Signal::new(1250.0),
        Scale::new(0.0, 2000.0, 50.0),
    )
    .describe(|value| format!("{value} ml"))
    .into()
}
```

## Examples

### Color

```rust
use crate::ui::{kokonutui::liquid_slider::LiquidSlider, slider::Scale, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    LiquidSlider::new("Orange juice", Signal::new(3.0), Scale::new(0.0, 8.0, 0.5))
        .describe(|value| format!("{value} dl"))
        .color(hex(0x00fb_923c))
        .into()
}
```

## ui/kokonutui/liquid_slider.rs

```rust
//! A glass that is filled by dragging, and whose water sloshes.

use super::super::{
    drawing::{drawing, fade, stroke},
    motion::Looping,
    pressable::Pressable,
    slider::Scale,
    theme::{Theme, hex},
    timer::every,
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{BuildContext, ExcludeSemantics, HitTestBehavior},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

type Describe = Rc<dyn Fn(f64) -> String>;

/// The amount is a signal you own.
#[derive(Clone)]
pub struct LiquidSlider {
    label: String,
    value: Signal<f64>,
    scale: Scale,
    describe: Describe,
    color: Color,
}

const WIDTH: f32 = 112.0;
const HEIGHT: f32 = 224.0;
/// How far below the rim a full glass ends.
const FREE: f32 = 16.0;
/// Half the height of the round openings, as seen from a little above.
const TILT: f32 = 9.0;
const COLUMNS: usize = 34;

/// The surface: columns of water that bob, and pull on their neighbours.
#[derive(Clone)]
struct Water {
    heights: [f32; COLUMNS],
    speeds: [f32; COLUMNS],
    /// How full it is, from 0 to 1, and how fast that changes.
    level: f32,
    rise: f32,
}

struct Local {
    water: RefCell<Water>,
    clock: Cell<Option<f32>>,
    /// Whether anything moves, so that frames are needed.
    moving: Signal<bool>,
    focus: FocusNode,
}

impl LiquidSlider {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>, scale: Scale) -> Self {
        Self {
            label: label.into(),
            value,
            scale,
            describe: Rc::new(move |value| scale.text(value)),
            color: hex(0x0038_bdf8),
        }
    }

    /// How an amount is written, such as "1,250 ml".
    #[must_use]
    pub fn describe(mut self, describe: impl Fn(f64) -> String + 'static) -> Self {
        self.describe = Rc::new(describe);
        self
    }

    /// Defaults to blue.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn set(&self, local: &Local, value: f64) {
        if self.value.set(self.scale.snap(value)) {
            local.moving.set(true);
        }
    }

    fn glass(&self, local: &Rc<Local>, theme: &Theme, still: bool) -> Widget {
        let goal = self.scale.fraction(self.value.get());
        let look = Look {
            water: self.color,
            line: theme.input,
            shine: fade(theme.foreground, 0.05),
        };
        let size = Size::new(WIDTH, TILT.mul_add(2.0, HEIGHT));
        let frame = move |water: &Water| drawing(size, (Shape::of(water), look), draw);
        if still || !local.moving.get() {
            local.clock.set(None);
            local.water.borrow_mut().rest_at(goal);
            return frame(&local.water.borrow());
        }
        let (moving, water) = (local.moving.clone(), local.clone());
        let local = local.clone();
        let sloshing = Looping::new(CLOCK, move |phase| {
            let last = local.clock.replace(Some(phase)).unwrap_or(phase);
            let time = ((phase - last).rem_euclid(1.0) * CLOCK.as_secs_f32()).min(0.05);
            let mut water = local.water.borrow_mut();
            for step in 0_u8..6 {
                let left = f32::from(step).mul_add(-STEP, time);
                if left > 0.0 {
                    water.step(goal, left.min(STEP));
                }
            }
            frame(&water)
        });
        let rest = move || {
            if water.water.borrow().is_still(goal) {
                water.moving.set(false);
            }
        };
        every(Duration::from_millis(250), moving, rest, sloshing)
    }

    fn build(&self, local: &Rc<Local>, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let value = self.value.get();
        let told = (self.describe)(value);
        let glass = self.glass(local, &theme, context.disable_animations());
        let glass = ExcludeSemantics::new(glass);
        let (keys, up, down) = (self.clone(), self.clone(), self.clone());
        let (at_keys, at_up, at_down) = (local.clone(), local.clone(), local.clone());
        let (scale, words) = (self.scale, told.clone());
        let slider = Pressable::new(self.label.clone(), move |_, _| glass.clone().into())
            .radius(12.0)
            .focus_node(local.focus.clone())
            .on_key(move |event| {
                let next = scale.key(event.code, value, TextDirection::Ltr);
                if let Some(next) = next {
                    keys.set(&at_keys, next);
                }
                next.is_some()
            })
            .semantics(move |own| {
                let (up, down) = (up.clone(), down.clone());
                let (at_up, at_down) = (at_up.clone(), at_down.clone());
                own.role(SemanticRole::Slider)
                    .value(words.clone())
                    .numeric_range(scale.min(), scale.max())
                    .numeric_value(value)
                    .numeric_step(scale.step())
                    .on_increase(move || up.set(&at_up, value + scale.step()))
                    .on_decrease(move || down.set(&at_down, value - scale.step()))
            });
        let to = {
            let (own, local) = (self.clone(), local.clone());
            Rc::new(move |y: f32| {
                let share = 1.0 - (y - TILT - FREE) / (HEIGHT - FREE);
                let length = own.scale.max() - own.scale.min();
                let share = f64::from(share.clamp(0.0, 1.0));
                own.set(&local, share.mul_add(length, own.scale.min()));
            })
        };
        let (stirred, focus, drag) = (local.clone(), local.focus.clone(), to.clone());
        let slider = GestureDetector::new(slider)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                focus.request_focus();
                to(event.local_position.y);
            })
            .on_pan_update(move |event| {
                let mut water = stirred.water.borrow_mut();
                water.stir(event.local_position.x / WIDTH, event.delta);
                drop(water);
                stirred.moving.set(true);
                drag(event.local_position.y);
            });
        let slider = MouseRegion::new(slider).cursor(MouseCursor::ResizeVertical);
        let label = Text::new(self.label.clone()).style(Theme::text(theme.muted_foreground));
        let amount = Text::new(told).style(Theme::title(theme.foreground).font_size(24.0));
        let words = Column::new([label, amount])
            .main_axis_size(MainAxisSize::Min)
            .spacing(2.0);
        Column::new([ExcludeSemantics::new(words).into(), Widget::from(slider)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
    }
}

const CLOCK: Duration = Duration::from_secs(60);
const STEP: f32 = 1.0 / 120.0;

impl Water {
    const fn at(level: f32) -> Self {
        Self {
            heights: [0.0; COLUMNS],
            speeds: [0.0; COLUMNS],
            level,
            rise: 0.0,
        }
    }

    const fn rest_at(&mut self, level: f32) {
        *self = Self::at(level);
    }

    /// Moves it on by `time`, to a level of `goal`.
    fn step(&mut self, goal: f32, time: f32) {
        const SPREAD: f32 = 1100.0;
        const TENSION: f32 = 30.0;
        const DAMPING: f32 = 2.4;
        let pull = 220.0_f32.mul_add(goal - self.level, -26.0 * self.rise);
        self.rise = pull.mul_add(time, self.rise);
        self.level = self.rise.mul_add(time, self.level);
        let before = self.heights;
        for (place, speed) in self.speeds.iter_mut().enumerate() {
            let own = before[place];
            let left = before[place.saturating_sub(1)];
            let right = before[(place + 1).min(COLUMNS - 1)];
            let force = SPREAD.mul_add(own.mul_add(-2.0, left + right), -TENSION * own);
            *speed = DAMPING.mul_add(-*speed, force).mul_add(time, *speed);
        }
        for (height, speed) in self.heights.iter_mut().zip(self.speeds) {
            *height = speed.mul_add(time, *height).clamp(-14.0, 14.0);
        }
    }

    /// A hand moves through it at `x`, from 0 to 1.
    fn stir(&mut self, x: f32, by: Offset) {
        for (place, speed) in (0_u8..).zip(self.speeds.iter_mut()) {
            let away = f32::from(place).mul_add(1.0 / 33.0, -x) * 7.0;
            let near = (-away * away).exp();
            // It is pushed ahead of the hand, and drawn along with it.
            let ahead = away * by.x * 6.0;
            *speed = ahead.mul_add(near, by.y.mul_add(near * 4.0, *speed));
        }
    }

    fn is_still(&self, goal: f32) -> bool {
        let calm = |all: &[f32], most: f32| all.iter().all(|one| one.abs() < most);
        (self.level - goal).abs() < 0.001
            && self.rise.abs() < 0.002
            && calm(&self.heights, 0.08)
            && calm(&self.speeds, 0.8)
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Look {
    water: Color,
    line: Color,
    shine: Color,
}

/// The surface as it is drawn: how far down it is in each column.
#[derive(Clone, PartialEq)]
struct Shape {
    level: f32,
    heights: [f32; COLUMNS],
}

impl Shape {
    fn of(water: &Water) -> Self {
        let full = HEIGHT - FREE;
        Self {
            level: water.level.clamp(0.0, 1.0).mul_add(-full, HEIGHT + TILT),
            heights: water.heights,
        }
    }
}

fn draw((shape, look): &(Shape, Look), canvas: &mut Canvas, size: Size) {
    let floor = size.height - TILT;
    let half = size.width / 2.0;
    let ellipse = |middle: f32| {
        Rect::from_origin_size(
            Offset::new(0.0, middle - TILT),
            Size::new(size.width, TILT * 2.0),
        )
    };
    // The near and the far edge of the surface, from left to right.
    let edge = |near: f32| {
        shape
            .heights
            .iter()
            .zip(0..=33_u8)
            .map(move |(height, place)| {
                let x = f32::from(place) / 33.0;
                let depth = 2.0_f32.mul_add(x, -1.0).powi(2);
                let depth = (1.0 - depth).max(0.0).sqrt() * TILT * near;
                let y = (shape.level + height).min(floor) + depth;
                Offset::new(x * size.width, y)
            })
    };
    if shape.level < floor - 0.5 {
        let mut body = Path::builder();
        body.move_to(Offset::new(0.0, floor));
        for point in edge(1.0) {
            body.line_to(point);
        }
        body.line_to(Offset::new(size.width, floor)).cubic_to(
            Offset::new(size.width, TILT.mul_add(1.33, floor)),
            Offset::new(0.0, TILT.mul_add(1.33, floor)),
            Offset::new(0.0, floor),
        );
        let paint = Paint::new().color(fade(look.water, 0.75));
        canvas.draw_path(Arc::new(body.build()), &paint, FillRule::NonZero);
        let mut surface = edge(-1.0).collect::<Vec<_>>();
        surface.extend(edge(1.0).rev());
        let mut top = Path::builder();
        top.add_polygon(&surface, true);
        let light = look.water.lerp_unclamped(Color::WHITE, 0.45);
        canvas.draw_path(
            Arc::new(top.build()),
            &Paint::new().color(light),
            FillRule::NonZero,
        );
    }
    let shine = Rect::from_origin_size(
        Offset::new(half * 0.24, TILT * 3.0),
        Size::new(6.0, TILT.mul_add(-5.0, size.height)),
    );
    canvas.draw_rrect(RRect::uniform(shine, 3.0), &Paint::new().color(look.shine));
    let line = stroke(look.line, 1.5);
    canvas.draw_oval(ellipse(TILT), &line);
    for x in [0.75, size.width - 0.75] {
        canvas.draw_line(Offset::new(x, TILT), Offset::new(x, floor), &line);
    }
    canvas.draw_arc(ellipse(floor), 0.0, std::f32::consts::PI, false, &line);
}

impl From<LiquidSlider> for Widget {
    fn from(value: LiquidSlider) -> Self {
        let level = value.scale.fraction(value.value.get_untracked());
        let local = move || {
            Rc::new(Local {
                water: RefCell::new(Water::at(level)),
                clock: Cell::new(None),
                moving: Signal::new(false),
                focus: FocusNode::new(),
            })
        };
        Self::with_mounted_value(local, move |local, context| value.build(local, context))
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
