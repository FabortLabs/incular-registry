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
    /// Where things are drawn to, and how strongly.
    attractor: Option<(Offset, f32)>,
    /// How strongly the pointer draws things, and from how far.
    pointer: (f32, f32),
}

struct World {
    bodies: RefCell<Vec<Moving>>,
    /// The phase of the last frame.
    clock: Cell<Option<f32>>,
    /// The body in the hand, and where the hand is.
    held: Cell<Option<(usize, Offset)>>,
    /// Where the pointer is.
    pointer: Cell<Option<Offset>>,
}

impl Gravity {
    #[must_use]
    pub fn new(size: Size, bodies: impl IntoIterator<Item = Body>) -> Self {
        Self {
            size,
            bodies: bodies.into_iter().collect(),
            pull: Offset::new(0.0, 900.0),
            bounce: 0.45,
            attractor: None,
            pointer: (0.0, 1.0),
        }
    }

    /// Draws everything to the point `at`, by `strength` pixels a second in
    /// each second. Set [`Gravity::pull`] to zero with it.
    #[must_use]
    pub const fn attractor(mut self, at: Offset, strength: f32) -> Self {
        self.attractor = Some((at, strength));
        self
    }

    /// The pointer draws what is less than `reach` away, by `strength` pixels
    /// a second in each second. Below zero it pushes away.
    #[must_use]
    pub const fn pointer(mut self, strength: f32, reach: f32) -> Self {
        self.pointer = (strength, reach.max(1.0));
        self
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

    /// How a point draws or pushes a body.
    fn draw(&self, body: &mut Moving, pointer: Option<Offset>, time: f32) {
        let mut speed = body.speed;
        let mut to = |goal: Offset, strength: f32, reach: f32| {
            let (x, y) = (goal.x - body.at.x, goal.y - body.at.y);
            let far = x.hypot(y);
            // Softer close by, so that nothing shoots through.
            let push = strength * time / far.max(body.radius);
            if far < reach {
                speed.x = x.mul_add(push, speed.x);
                speed.y = y.mul_add(push, speed.y);
            }
        };
        if let Some((goal, strength)) = self.attractor {
            to(goal, strength, f32::INFINITY);
        }
        if let Some(goal) = pointer {
            to(goal, self.pointer.0, self.pointer.1);
        }
        if self.attractor.is_some() {
            // Or everything would go around it for ever.
            let kept = time.mul_add(-1.5, 1.0);
            speed = Offset::new(speed.x * kept, speed.y * kept);
        }
        body.speed = speed;
    }

    /// Moves everything on by a small `time`.
    fn step(
        &self,
        bodies: &mut [Moving],
        held: Option<(usize, Offset)>,
        pointer: Option<Offset>,
        time: f32,
    ) {
        for (index, body) in bodies.iter_mut().enumerate() {
            if let Some((_, hand)) = held.filter(|(held, _)| *held == index) {
                // The hand is followed, which gives it the speed to fly with.
                body.speed = Offset::new((hand.x - body.at.x) * 14.0, (hand.y - body.at.y) * 14.0);
            } else {
                body.speed.x = self.pull.x.mul_add(time, body.speed.x);
                body.speed.y = self.pull.y.mul_add(time, body.speed.y);
                self.draw(body, pointer, time);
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
                let (held, pointer) = (world.held.get(), world.pointer.get());
                self.step(&mut bodies, held, pointer, left.min(STEP));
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
        let all = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(Stack::new(shown).clip_behavior(Clip::HardEdge));
        if self.pointer.0.abs() <= f32::EPSILON {
            return all.into();
        }
        let (hover, leave) = (world.clone(), world.clone());
        MouseRegion::new(all)
            .on_hover(move |event| hover.pointer.set(Some(event.local_position)))
            .on_exit(move |_| leave.pointer.set(None))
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
                pointer: Cell::new(None),
            })
        };
        Self::with_mounted_value(world, move |world, context| {
            if context.disable_animations() {
                // Straight to where everything lies.
                let mut bodies = world.bodies.borrow_mut();
                for _ in 0..1500 {
                    value.step(&mut bodies, None, None, 1.0 / 240.0);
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
