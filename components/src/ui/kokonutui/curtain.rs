//! A curtain of cloth that moves in the wind and under the hand.

use super::super::{drawing::filling, letters::position, motion::Looping, theme::Theme};
use incular::{
    prelude::*,
    rendering::{VertexMode, Vertices},
};
use std::{
    cell::{Cell, RefCell},
    f32::consts::TAU,
    rc::Rc,
    time::Duration,
};

/// As large as its parent, for behind a page. Push it with the pointer, or
/// drag it.
#[derive(Clone)]
pub struct Curtain {
    child: Widget,
    wind: f32,
    pleat: f32,
    colors: Option<[Color; 2]>,
}

impl Curtain {
    /// `child` goes in front of the cloth.
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            wind: 1.0,
            pleat: 22.0,
            colors: None,
        }
    }

    /// How hard it blows. Defaults to 1; without wind the cloth hangs still.
    #[must_use]
    pub const fn wind(mut self, wind: f32) -> Self {
        self.wind = wind.max(0.0);
        self
    }

    /// How deep the folds along the top are. Defaults to 22.
    #[must_use]
    pub const fn pleat(mut self, depth: f32) -> Self {
        self.pleat = depth.max(0.0);
        self
    }

    /// In the light and in the shade. Defaults to colours of the theme.
    #[must_use]
    pub const fn colors(mut self, lit: Color, shade: Color) -> Self {
        self.colors = Some([lit, shade]);
        self
    }
}

type Point = [f32; 3];

/// A thread between two points.
struct Thread {
    ends: [usize; 2],
    length: f32,
    /// Only kept from getting shorter, so that the cloth folds softly.
    soft: bool,
}

struct Cloth {
    size: Size,
    columns: usize,
    points: Vec<Point>,
    before: Vec<Point>,
    threads: Vec<Thread>,
}

/// The least distance between two points of the cloth.
const LEAST: f32 = 16.0;
/// How much closer the points are along the rod than in the cloth.
const GATHER: f32 = 0.8;

impl Cloth {
    fn new(size: Size, pleat: f32) -> Self {
        /// How many points there are from side to side at most.
        const COLUMNS: f32 = 46.0;
        // It is a little larger than what is seen of it.
        let wide = size.width * 1.16;
        let rest = (wide / COLUMNS / GATHER).max(LEAST);
        let apart = rest * GATHER;
        let columns = (2..400_usize).find(|count| position(*count - 1) * apart >= wide);
        let columns = columns.unwrap_or(400);
        let tall = size.height * 1.12;
        let rows = (2..400_usize).find(|count| position(*count - 1) * rest >= tall);
        let rows = rows.unwrap_or(400);
        let left = position(columns - 1).mul_add(-apart, size.width) / 2.0;
        // Folds are a little uneven, as when they are laid by hand.
        let mut phase = 0.0_f32;
        let folds = (0..columns).map(|column| {
            let depth = phase.sin() * (position(column) * 0.37).cos().mul_add(0.2, 0.8);
            phase += (position(column) * 0.9).sin().mul_add(0.3, 1.0) * TAU / 4.0;
            depth * pleat
        });
        let folds: Vec<f32> = folds.collect();
        let points = (0..rows).flat_map(|row| {
            let y = (position(row) - 0.5) * rest;
            let folds = folds.iter().enumerate();
            folds.map(move |(column, depth)| [position(column).mul_add(apart, left), y, *depth])
        });
        let points: Vec<Point> = points.collect();
        let mut threads = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let at = row * columns + column;
                let mut thread = |to: usize, soft: bool| {
                    threads.push(Thread {
                        ends: [at, to],
                        length: if soft { rest * 2.0 } else { rest },
                        soft,
                    });
                };
                if row > 0 && column + 1 < columns {
                    thread(at + 1, false);
                }
                if row + 1 < rows {
                    thread(at + columns, false);
                }
                if row > 0 && column + 2 < columns {
                    thread(at + 2, true);
                }
                if row + 2 < rows {
                    thread(at + columns * 2, true);
                }
            }
        }
        Self {
            size,
            columns,
            before: points.clone(),
            points,
            threads,
        }
    }

    /// Moves everything on by one step.
    fn step(&mut self, time: f32, wind: f32, hand: Option<Hand>) {
        const STEP: f32 = 1.0 / 60.0;
        for (point, before) in (self.points.iter_mut().zip(&mut self.before)).skip(self.columns) {
            let force = force(*point, time, wind, hand);
            let mut now = *point;
            for (side, force) in force.into_iter().enumerate() {
                let speed = (point[side] - before[side]) * 0.986;
                now[side] = force.mul_add(STEP * STEP, point[side] + speed);
            }
            *before = *point;
            *point = now;
        }
        for _ in 0..4 {
            for thread in &self.threads {
                self.points = {
                    let mut points = std::mem::take(&mut self.points);
                    pull(&mut points, thread, self.columns);
                    points
                };
            }
            if let Some(Hand {
                at,
                held: Some(held),
                ..
            }) = hand
                && let Some(point) = self.points.get_mut(held)
            {
                (point[0], point[1]) = (at.x, at.y);
            }
        }
    }

    /// The point that is closest to a place, apart from those on the rod.
    fn nearest(&self, place: Offset) -> Option<usize> {
        let far = |point: &Point| (point[0] - place.x).hypot(point[1] - place.y);
        let points = self.points.iter().enumerate().skip(self.columns);
        let nearest = points.min_by(|(_, one), (_, other)| far(one).total_cmp(&far(other)));
        nearest.map(|(index, _)| index)
    }

    /// Triangles, each corner in the colour of its light.
    fn mesh(&self, [lit, shade]: [Color; 2]) -> Option<Vertices> {
        /// How far away it is looked at from.
        const FAR: f32 = 900.0;
        let columns = self.columns;
        let last = self.points.len().checked_sub(1)?;
        let middle = super::super::drawing::center(self.size);
        let points = self.points.iter().enumerate();
        let (places, colors): (Vec<Offset>, Vec<Color>) = points
            .map(|(at, [x, y, z])| {
                let near = FAR / (FAR + z);
                let place = Offset::new(
                    (x - middle.x).mul_add(near, middle.x),
                    (y - middle.y).mul_add(near, middle.y),
                );
                let column = at % columns;
                let left = if column == 0 { at } else { at - 1 };
                let right = if column + 1 == columns { at } else { at + 1 };
                let up = at.checked_sub(columns).unwrap_or(at);
                let down = if at + columns > last {
                    at
                } else {
                    at + columns
                };
                let across = less(self.points[right], self.points[left]);
                let along = less(self.points[down], self.points[up]);
                (
                    place,
                    shade.lerp_unclamped(lit, light(cross(along, across))),
                )
            })
            .unzip();
        let cells = (0..last.saturating_sub(columns)).filter(|at| at % columns + 1 < columns);
        let corners = cells.flat_map(|at| {
            let (right, down) = (at + 1, at + columns);
            [at, right, down, right, down + 1, down]
        });
        let corners: Vec<usize> = corners.collect();
        let places: Vec<Offset> = corners.iter().map(|corner| places[*corner]).collect();
        let colors: Vec<Color> = corners.iter().map(|corner| colors[*corner]).collect();
        let mesh = Vertices::new(VertexMode::Triangles, &places, None).ok()?;
        mesh.with_colors(&colors).ok()
    }
}

fn less(one: Point, other: Point) -> Point {
    [one[0] - other[0], one[1] - other[1], one[2] - other[2]]
}

fn cross(one: Point, other: Point) -> Point {
    [
        one[1].mul_add(other[2], -(one[2] * other[1])),
        one[2].mul_add(other[0], -(one[0] * other[2])),
        one[0].mul_add(other[1], -(one[1] * other[0])),
    ]
}

/// How much light a side that faces `normal` has, from 0 to 1: a soft light
/// from the upper left, and some shine.
fn light(normal: Point) -> f32 {
    /// Where the light comes from.
    const LIGHT: Point = [-0.435, -0.532, -0.677];
    let dot = |one: Point, other: Point| {
        one[0].mul_add(other[0], one[1].mul_add(other[1], one[2] * other[2]))
    };
    let length = dot(normal, normal).sqrt().max(f32::MIN_POSITIVE);
    // Both sides of the cloth are lit.
    let length = if normal[2] > 0.0 { -length } else { length };
    let normal = normal.map(|side| side / length);
    let facing = dot(normal, LIGHT).max(0.0);
    let wrapped = facing.mul_add(0.8, 0.2);
    // What goes straight to the eye.
    let back = 2.0_f32.mul_add(facing * normal[2], -LIGHT[2]);
    let shine = (-back).max(0.0).powi(18);
    wrapped.mul_add(wrapped, shine * 0.15).clamp(0.0, 1.0)
}

#[derive(Clone, Copy)]
struct Hand {
    at: Offset,
    speed: Offset,
    /// The point that is dragged.
    held: Option<usize>,
}

/// Gravity, the wind and the hand.
fn force([x, y, _]: Point, time: f32, wind: f32, hand: Option<Hand>) -> Point {
    const REACH: f32 = 90.0;
    let mut force = [0.0, 980.0, 0.0];
    if wind > 0.0 {
        // Gusts roll across the cloth, and swell.
        let slow = x.mul_add(0.006, time * 0.9).sin() * 0.6;
        let quick = x.mul_add(0.013, y.mul_add(0.004, time * -1.7)).sin() * 0.4;
        let swell = (time * 0.35).sin().mul_add(0.4, 0.6);
        force[2] += (slow + quick) * swell * wind * 260.0 * y / 600.0;
        force[0] = (y.mul_add(0.003, time * 0.5).sin() * wind).mul_add(30.0, force[0]);
    }
    if let Some(hand) = hand {
        let near = 1.0 - (x - hand.at.x).hypot(y - hand.at.y) / REACH;
        if near > 0.0 {
            let push = near * near;
            force[2] = push.mul_add(4_200.0, force[2]);
            force[0] = (push * hand.speed.x).mul_add(12.0, force[0]);
            force[1] = (push * hand.speed.y).mul_add(12.0, force[1]);
        }
    }
    force
}

/// Brings both ends of a thread to its length. The first `pinned` points hang
/// on the rod.
fn pull(points: &mut [Point], thread: &Thread, pinned: usize) {
    let [one, other] = thread.ends;
    let (Some(from), Some(to)) = (points.get(one).copied(), points.get(other).copied()) else {
        return;
    };
    let way = less(to, from);
    let far = way[0].hypot(way[1]).hypot(way[2]).max(f32::MIN_POSITIVE);
    let off = (far - thread.length) / far;
    if thread.soft && off > 0.0 {
        return;
    }
    let off = if thread.soft { off * 0.25 } else { off };
    let free = [one, other].map(|end| if end < pinned { 0.0_f32 } else { 1.0 });
    let share = off / (free[0] + free[1]).max(1.0);
    for side in 0..3 {
        points[one][side] = (way[side] * share).mul_add(free[0], from[side]);
        points[other][side] = (way[side] * share).mul_add(-free[1], to[side]);
    }
}

struct World {
    cloth: RefCell<Cloth>,
    /// The phase of the last frame, and the time since the start.
    clock: Cell<(Option<f32>, f32)>,
    hand: Cell<Option<Hand>>,
}

/// One round of the clock.
const CLOCK: Duration = Duration::from_secs(60);

impl World {
    fn new(size: Size, own: &Curtain) -> Self {
        let mut cloth = Cloth::new(size, own.pleat);
        // It has hung for a while when it is first seen.
        for step in 0..90_u8 {
            cloth.step(f32::from(step) / 60.0, own.wind, None);
        }
        Self {
            cloth: RefCell::new(cloth),
            clock: Cell::new((None, 1.5)),
            hand: Cell::new(None),
        }
    }

    fn advance(&self, phase: f32, wind: f32) {
        let (last, time) = self.clock.get();
        let passed = (phase - last.unwrap_or(phase)).rem_euclid(1.0) * CLOCK.as_secs_f32();
        // At most three steps, so that a slow computer sees it move slower.
        let steps = [1.0_f32, 2.0, 3.0].into_iter();
        let steps = steps.filter(|step| step / 60.0 <= passed.mul_add(1.0, 0.004));
        let mut now = time;
        let mut cloth = self.cloth.borrow_mut();
        let mut moved = last.is_none();
        for _ in steps {
            now += 1.0 / 60.0;
            cloth.step(now, wind, self.hand.get());
            moved = true;
        }
        if let Some(mut hand) = self.hand.get() {
            hand.speed = Offset::ZERO;
            self.hand.set(Some(hand));
        }
        if moved {
            self.clock.set((Some(phase), now));
        }
    }

    /// The pointer moved to `at`.
    fn touch(&self, at: Offset) {
        let before = self.hand.get();
        let last = before.map_or(at, |hand| hand.at);
        self.hand.set(Some(Hand {
            at,
            speed: Offset::new(at.x - last.x, at.y - last.y),
            held: before.and_then(|hand| hand.held),
        }));
    }
}

/// A mesh is compared by whether it is the same one.
struct Frame(Option<Rc<Vertices>>);

impl PartialEq for Frame {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(one), Some(other)) => Rc::ptr_eq(one, other),
            (None, None) => true,
            _ => false,
        }
    }
}

fn draw(Frame(mesh): &Frame, canvas: &mut Canvas, _: Size) {
    if let Some(mesh) = mesh {
        // It only fails for a mesh without colours.
        let drawn = canvas.draw_colored_vertices(mesh, 1.0);
        debug_assert!(drawn.is_ok(), "the mesh has colours");
    }
}

impl Curtain {
    fn hang(&self, size: Size, theme: &Theme, world: &Rc<RefCell<Option<Rc<World>>>>) -> Widget {
        let kept = world.borrow().clone();
        let kept = kept.filter(|world| world.cloth.borrow().size == size);
        let own = kept.unwrap_or_else(|| {
            let new = Rc::new(World::new(size, self));
            *world.borrow_mut() = Some(new.clone());
            new
        });
        let colors = self.colors.unwrap_or_else(|| {
            let lit = theme.background.lerp_unclamped(theme.foreground, 0.03);
            [lit, theme.background.lerp_unclamped(theme.foreground, 0.32)]
        });
        let (moving, wind) = (own.clone(), self.wind);
        let cloth = Looping::new(CLOCK, move |phase| {
            moving.advance(phase, wind);
            filling(Frame(moving.cloth.borrow().mesh(colors).map(Rc::new)), draw)
        });
        let (hover, leave) = (own.clone(), own.clone());
        let cloth = MouseRegion::new(cloth)
            .on_hover(move |event| hover.touch(event.local_position))
            .on_exit(move |_| leave.hand.set(None));
        let (down, drag, up) = (own.clone(), own.clone(), own);
        let cloth = GestureDetector::new(cloth)
            .on_pan_start(move |event| {
                let held = down.cloth.borrow().nearest(event.local_position);
                down.hand.set(Some(Hand {
                    at: event.local_position,
                    speed: Offset::ZERO,
                    held,
                }));
            })
            .on_pan_update(move |event| drag.touch(event.local_position))
            .on_pan_end(move |_| up.hand.set(None))
            .exclude_from_semantics(true);
        ClipRect::new(cloth).into()
    }
}

impl From<Curtain> for Widget {
    fn from(value: Curtain) -> Self {
        Self::with_mounted_value(
            || Rc::new(RefCell::new(None)),
            move |world, context| {
                let (own, world, theme) = (value.clone(), Rc::clone(world), Theme::of(context));
                let cloth = LayoutBuilder::new(move |_, room| {
                    own.hang(
                        Size::new(room.max_width(), room.max_height()),
                        &theme,
                        &world,
                    )
                });
                Stack::new([
                    Self::from(Positioned::fill(cloth)),
                    Positioned::fill(value.child.clone()).into(),
                ])
                .into()
            },
        )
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
