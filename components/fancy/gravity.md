# Gravity

Things that fall into a box, pile up, and can be thrown.

```sh
cargo incular add fancy/gravity
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{
    drawing::readable, fancy::gravity::{Body, Gravity},
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

const SIZE: Size = Size {
    width: 380.0,
    height: 260.0,
};

pub fn preview() -> Widget {
    example(Offset::new(0.0, 900.0), 0.45, 0.0)
}

fn example(pull: Offset, bounce: f32, push: f32) -> Widget {
    let balls = [
        ("A", 60.0, 40.0, 34.0, 0x00f8_7171),
        ("B", 150.0, 30.0, 26.0, 0x0060_a5fa),
        ("C", 240.0, 50.0, 40.0, 0x00fb_bf24),
        ("D", 320.0, 30.0, 24.0, 0x0034_d399),
        ("E", 110.0, 110.0, 30.0, 0x00a7_8bfa),
        ("F", 200.0, 130.0, 22.0, 0x00f4_72b6),
        ("G", 300.0, 130.0, 32.0, 0x0022_d3ee),
    ];
    let balls = balls.map(|(letter, x, y, radius, color)| {
        let color = hex(color);
        let style = Theme::title(readable(color)).font_size(radius * 0.8);
        let ball = Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(Text::new(letter).style(style));
        // Out from the middle.
        let speed = Offset::new((x - 190.0) / 190.0 * push, (y - 80.0) / 50.0 * push);
        Body::new(radius, Offset::new(x, y), ball).speed(speed)
    });
    let gravity = Gravity::new(SIZE, balls).pull(pull).bounce(bounce);
    Builder::new(move |context: &BuildContext<'_>| {
        let line = Theme::of(context).border;
        Container::new()
            .foreground_decoration(BoxDecoration::new().border(Border::new(1.0, line)))
            .child(gravity.clone())
            .into()
    })
    .into()
}
```

## Examples

### Weightless

```rust
use crate::ui::{
    drawing::readable, fancy::gravity::{Body, Gravity},
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

const SIZE: Size = Size {
    width: 380.0,
    height: 260.0,
};

pub fn weightless() -> Widget {
    example(Offset::ZERO, 1.0, 120.0)
}

fn example(pull: Offset, bounce: f32, push: f32) -> Widget {
    let balls = [
        ("A", 60.0, 40.0, 34.0, 0x00f8_7171),
        ("B", 150.0, 30.0, 26.0, 0x0060_a5fa),
        ("C", 240.0, 50.0, 40.0, 0x00fb_bf24),
        ("D", 320.0, 30.0, 24.0, 0x0034_d399),
        ("E", 110.0, 110.0, 30.0, 0x00a7_8bfa),
        ("F", 200.0, 130.0, 22.0, 0x00f4_72b6),
        ("G", 300.0, 130.0, 32.0, 0x0022_d3ee),
    ];
    let balls = balls.map(|(letter, x, y, radius, color)| {
        let color = hex(color);
        let style = Theme::title(readable(color)).font_size(radius * 0.8);
        let ball = Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(Text::new(letter).style(style));
        // Out from the middle.
        let speed = Offset::new((x - 190.0) / 190.0 * push, (y - 80.0) / 50.0 * push);
        Body::new(radius, Offset::new(x, y), ball).speed(speed)
    });
    let gravity = Gravity::new(SIZE, balls).pull(pull).bounce(bounce);
    Builder::new(move |context: &BuildContext<'_>| {
        let line = Theme::of(context).border;
        Container::new()
            .foreground_decoration(BoxDecoration::new().border(Border::new(1.0, line)))
            .child(gravity.clone())
            .into()
    })
    .into()
}
```

## ui/fancy/gravity.rs

```rust
//! Things that fall into a box, pile up, and can be thrown.

use super::super::motion::Looping;
use incular::{
    config::Clip,
    prelude::*,
    widgets::{HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

/// Something round. Others bump into its circle, whatever it looks like.
#[derive(Clone)]
pub struct Body {
    look: Widget,
    radius: f32,
    start: Offset,
    speed: Offset,
}

impl Body {
    /// `look` is as large as its circle: twice the `radius` both ways.
    /// `start` is where its middle is at first.
    #[must_use]
    pub fn new(radius: f32, start: Offset, look: impl Into<Widget>) -> Self {
        Self {
            look: look.into(),
            radius,
            start,
            speed: Offset::ZERO,
        }
    }

    /// How it moves at first, in pixels a second.
    #[must_use]
    pub fn speed(mut self, speed: Offset) -> Self {
        self.speed = speed;
        self
    }
}

/// Where a body is and how it moves, in pixels and seconds.
#[derive(Clone, Copy)]
struct Moving {
    at: Offset,
    speed: Offset,
    turn: f32,
    radius: f32,
}

#[derive(Clone)]
pub struct Gravity {
    size: Size,
    bodies: Rc<[Body]>,
    pull: Offset,
    bounce: f32,
}

struct World {
    bodies: RefCell<Vec<Moving>>,
    /// The phase of the last frame.
    clock: Cell<Option<f32>>,
    /// The body in the hand, and where the hand is.
    held: Cell<Option<(usize, Offset)>>,
}

impl Gravity {
    #[must_use]
    pub fn new(size: Size, bodies: impl IntoIterator<Item = Body>) -> Self {
        Self {
            size,
            bodies: bodies.into_iter().collect(),
            pull: Offset::new(0.0, 900.0),
            bounce: 0.45,
        }
    }

    /// How fast things get faster, in pixels a second in each second.
    /// Defaults to 900 down.
    #[must_use]
    pub const fn pull(mut self, pull: Offset) -> Self {
        self.pull = pull;
        self
    }

    /// How much of its speed a thing keeps when it hits something, from 0 to
    /// 1. Defaults to 0.45.
    #[must_use]
    pub const fn bounce(mut self, bounce: f32) -> Self {
        self.bounce = bounce;
        self
    }

    /// Moves everything on by a small `time`.
    fn step(&self, bodies: &mut [Moving], held: Option<(usize, Offset)>, time: f32) {
        for (index, body) in bodies.iter_mut().enumerate() {
            if let Some((_, hand)) = held.filter(|(held, _)| *held == index) {
                // The hand is followed, which gives it the speed to fly with.
                body.speed = Offset::new((hand.x - body.at.x) * 14.0, (hand.y - body.at.y) * 14.0);
            } else {
                body.speed.x = self.pull.x.mul_add(time, body.speed.x);
                body.speed.y = self.pull.y.mul_add(time, body.speed.y);
            }
            body.at.x = body.speed.x.mul_add(time, body.at.x);
            body.at.y = body.speed.y.mul_add(time, body.at.y);
            // As if it rolled.
            body.turn = (body.speed.x / body.radius).mul_add(time, body.turn);
        }
        for one in 0..bodies.len() {
            let (before, after) = bodies.split_at_mut(one);
            if let Some(two) = after.first_mut() {
                for one in before {
                    bump(one, two, self.bounce);
                }
            }
        }
        for body in bodies {
            let wall = |at: &mut f32, speed: &mut f32, room: f32| {
                let end = (room - body.radius).max(body.radius);
                if *at < body.radius || *at > end {
                    *at = at.clamp(body.radius, end);
                    *speed *= -self.bounce;
                }
            };
            wall(&mut body.at.x, &mut body.speed.x, self.size.width);
            let falling = body.speed.y;
            wall(&mut body.at.y, &mut body.speed.y, self.size.height);
            if (body.speed.y - falling).abs() > f32::EPSILON {
                // The floor holds it back.
                body.speed.x *= 0.98;
            }
        }
    }

    /// Moves everything on to `phase` of the clock.
    fn advance(&self, world: &World, phase: f32) {
        /// Small enough that nothing falls through anything.
        const STEP: f32 = 1.0 / 240.0;
        let last = world.clock.replace(Some(phase)).unwrap_or(phase);
        // After a pause, it goes on where it was.
        let time = ((phase - last).rem_euclid(1.0) * CLOCK.as_secs_f32()).min(0.05);
        let mut bodies = world.bodies.borrow_mut();
        for step in 0_u8..12 {
            let left = f32::from(step).mul_add(-STEP, time);
            if left > 0.0 {
                self.step(&mut bodies, world.held.get(), left.min(STEP));
            }
        }
    }

    fn frame(&self, world: &Rc<World>) -> Widget {
        let bodies = world.bodies.borrow();
        let shown = bodies.iter().zip(self.bodies.iter()).enumerate();
        let shown = shown.map(|(index, (moving, body))| {
            let (down, drag, up, cancel) =
                (world.clone(), world.clone(), world.clone(), world.clone());
            let look = SizedBox::new()
                .width(body.radius * 2.0)
                .height(body.radius * 2.0)
                .child(Transform::rotation(moving.turn, body.look.clone()));
            let look = GestureDetector::new(look)
                .on_pan_down(move |_| {
                    let at = down.bodies.borrow().get(index).map(|body| body.at);
                    down.held.set(at.map(|at| (index, at)));
                })
                .on_pan_update(move |event| {
                    if let Some((index, at)) = drag.held.get() {
                        let at = Offset::new(at.x + event.delta.x, at.y + event.delta.y);
                        drag.held.set(Some((index, at)));
                    }
                })
                .on_pan_end(move |_| up.held.set(None))
                .on_pan_cancel(move || cancel.held.set(None))
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true);
            let look = Positioned::new(MouseRegion::new(look).cursor(MouseCursor::Grab))
                .left(moving.at.x - body.radius)
                .top(moving.at.y - body.radius);
            KeyedSubtree::new(ValueKey::new(index), look)
        });
        SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(Stack::new(shown).clip_behavior(Clip::HardEdge))
            .into()
    }
}

/// Pushes two bodies apart that are in each other. The larger one is heavier.
fn bump(one: &mut Moving, two: &mut Moving, bounce: f32) {
    let (x, y) = (two.at.x - one.at.x, two.at.y - one.at.y);
    let far = x.hypot(y);
    let over = one.radius + two.radius - far;
    if over <= 0.0 || far <= f32::EPSILON {
        return;
    }
    let (x, y) = (x / far, y / far);
    let weights = [one.radius.powi(2), two.radius.powi(2)];
    let share = weights[1] / (weights[0] + weights[1]);
    let way = Offset::new(x, y);
    one.at = shifted(one.at, way, -over * share);
    two.at = shifted(two.at, way, over * (1.0 - share));
    let meeting = (two.speed.x - one.speed.x).mul_add(x, (two.speed.y - one.speed.y) * y);
    if meeting < 0.0 {
        // Slow ones come to rest on each other.
        let bounce = if meeting < -40.0 { bounce } else { 0.0 };
        let push = -(1.0 + bounce) * meeting;
        one.speed = shifted(one.speed, way, -push * share);
        two.speed = shifted(two.speed, way, push * (1.0 - share));
    }
}

/// `from`, moved by `far` in the direction of `way`.
fn shifted(from: Offset, way: Offset, far: f32) -> Offset {
    Offset::new(way.x.mul_add(far, from.x), way.y.mul_add(far, from.y))
}

/// One round of the clock.
const CLOCK: Duration = Duration::from_secs(60);

impl From<Gravity> for Widget {
    fn from(value: Gravity) -> Self {
        let bodies = value.bodies.clone();
        let world = move || {
            let bodies = bodies.iter().map(|body| Moving {
                at: body.start,
                speed: body.speed,
                turn: 0.0,
                radius: body.radius,
            });
            Rc::new(World {
                bodies: RefCell::new(bodies.collect()),
                clock: Cell::new(None),
                held: Cell::new(None),
            })
        };
        Self::with_mounted_value(world, move |world, context| {
            if context.disable_animations() {
                // Straight to where everything lies.
                let mut bodies = world.bodies.borrow_mut();
                for _ in 0..1500 {
                    value.step(&mut bodies, None, 1.0 / 240.0);
                }
                drop(bodies);
                return value.frame(world);
            }
            let (own, world) = (value.clone(), world.clone());
            Looping::new(CLOCK, move |phase| {
                own.advance(&world, phase);
                own.frame(&world)
            })
            .into()
        })
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
