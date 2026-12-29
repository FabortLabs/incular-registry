# Sketch

What a drawing of boxes and arrows says: strokes of a pen, read as shapes and the links between them.

```sh
cargo incular add kokonutui/sketch
```

- Works with incular 0.1.6

## ui/kokonutui/sketch.rs

```rust
//! What a drawing of boxes and arrows says: strokes of a pen, read as shapes
//! and the links between them.

use incular::prelude::*;
use std::{collections::BTreeSet, f32::consts::TAU};

/// The shapes that are recognized.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShapeKind {
    Box,
    Circle,
    Diamond,
    Triangle,
}

impl ShapeKind {
    pub const ALL: [Self; 4] = [Self::Box, Self::Circle, Self::Diamond, Self::Triangle];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Circle => "circle",
            Self::Diamond => "diamond",
            Self::Triangle => "triangle",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub id: u32,
    pub kind: ShapeKind,
    pub frame: Rect,
    /// Empty until it is named.
    pub label: String,
}

/// An arrow between two shapes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    pub id: u32,
    pub from: u32,
    pub to: u32,
}

/// A stroke that is no shape and no link: a line, or handwriting.
#[derive(Clone, Debug, PartialEq)]
pub struct Ink {
    pub id: u32,
    pub points: Vec<Offset>,
}

/// A drawing, as data that is small enough to send to a model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    pub shapes: Vec<Shape>,
    pub links: Vec<Link>,
    pub ink: Vec<Ink>,
}

/// Evenly spaced points that a finished line is drawn with.
pub const SAMPLES: u16 = 72;
const GRID: f32 = 8.0;
const MIN_SHAPE: f32 = 34.0;
/// How far from a shape a line can end and still reach it.
const REACH: f32 = 34.0;
const GAP: f32 = 7.0;

fn distance(a: Offset, b: Offset) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// How long the line through `points` is.
#[must_use]
pub fn length(points: &[Offset]) -> f32 {
    let pairs = points.windows(2);
    pairs.map(|pair| distance(pair[0], pair[1])).sum()
}

fn middle(frame: Rect) -> Offset {
    Offset::new(
        frame.origin.x + frame.size.width / 2.0,
        frame.origin.y + frame.size.height / 2.0,
    )
}

fn around(points: &[Offset]) -> Rect {
    let first = points.first().copied().unwrap_or(Offset::ZERO);
    let (low, high) = points.iter().fold((first, first), |(low, high), at| {
        (
            Offset::new(low.x.min(at.x), low.y.min(at.y)),
            Offset::new(high.x.max(at.x), high.y.max(at.y)),
        )
    });
    Rect::from_origin_size(low, Size::new(high.x - low.x, high.y - low.y))
}

/// The same line, as `count` evenly spaced points.
#[must_use]
pub fn resample(points: &[Offset], count: u16) -> Vec<Offset> {
    let Some(last) = points.last() else {
        return Vec::new();
    };
    // How far along the line each point is.
    let lengths = points.windows(2).scan(0.0, |along, pair| {
        *along += distance(pair[0], pair[1]);
        Some(*along)
    });
    let behind: Vec<f32> = std::iter::once(0.0).chain(lengths).collect();
    let whole = behind.last().copied().unwrap_or_default();
    let gap = whole / f32::from(count.saturating_sub(1).max(1));
    (0..count)
        .map(|index| {
            let along = f32::from(index) * gap;
            let next = behind.partition_point(|behind| *behind <= along);
            let (Some(to), Some(end)) = (points.get(next), behind.get(next)) else {
                return *last;
            };
            let before = next.saturating_sub(1);
            let part = (along - behind[before]) / (end - behind[before]);
            points[before].lerp(to, part)
        })
        .collect()
}

/// The points around a finished shape with rounded corners. The last is the
/// first again.
#[must_use]
pub fn outline(kind: ShapeKind, frame: Rect) -> Vec<Offset> {
    let at = |x: f32, y: f32| {
        Offset::new(
            frame.size.width.mul_add(x, frame.origin.x),
            frame.size.height.mul_add(y, frame.origin.y),
        )
    };
    let (corners, round) = match kind {
        ShapeKind::Circle => {
            let turns = (0..SAMPLES).map(|index| f32::from(index) / f32::from(SAMPLES - 1));
            return turns
                .map(|turn| {
                    let (sin, cos) = (turn * TAU).sin_cos();
                    at(sin.mul_add(0.5, 0.5), cos.mul_add(-0.5, 0.5))
                })
                .collect();
        }
        ShapeKind::Box => (
            vec![at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)],
            0.22,
        ),
        ShapeKind::Diamond => (
            vec![at(0.5, 0.0), at(1.0, 0.5), at(0.5, 1.0), at(0.0, 0.5)],
            0.12,
        ),
        ShapeKind::Triangle => (vec![at(0.5, 0.0), at(1.0, 1.0), at(0.0, 1.0)], 0.12),
    };
    let radius = frame.size.width.min(frame.size.height) * round;
    let toward = |from: Offset, to: Offset| {
        let part = radius / distance(from, to).max(1.0);
        from.lerp(&to, part.min(0.5))
    };
    let mut points = Vec::new();
    for (index, corner) in corners.iter().enumerate() {
        let before = corners[(index + corners.len() - 1) % corners.len()];
        let after = corners[(index + 1) % corners.len()];
        let (start, end) = (toward(*corner, before), toward(*corner, after));
        points.extend((0_u8..=6).map(|step| {
            let part = f32::from(step) / 6.0;
            let bend = start.lerp(corner, part);
            bend.lerp(&corner.lerp(&end, part), part)
        }));
    }
    points.extend(points.first().copied());
    points
}

/// The points of `target`, a closed line, each next to the point of `raw`
/// that it is to take the place of.
#[must_use]
pub fn aligned(target: &[Offset], raw: &[Offset]) -> Vec<Offset> {
    let Some((_, ring)) = target.split_last() else {
        return raw.to_vec();
    };
    let back: Vec<_> = ring.iter().rev().copied().collect();
    let from = |way: &[Offset], start: usize| -> Vec<Offset> {
        way.iter()
            .cycle()
            .skip(start)
            .take(raw.len())
            .copied()
            .collect()
    };
    let ways = [ring, &back];
    let turned = ways
        .into_iter()
        .flat_map(|way| (0..way.len()).step_by(2).map(move |start| from(way, start)));
    let far = |way: &[Offset]| -> f32 {
        let pairs = way.iter().zip(raw).step_by(4);
        pairs.map(|(to, from)| distance(*to, *from)).sum()
    };
    turned
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or_else(|| raw.to_vec())
}

fn nearest(point: Offset, line: &[Offset]) -> f32 {
    let away = line.iter().map(|at| distance(*at, point));
    away.fold(f32::INFINITY, f32::min)
}

/// The closed shape that a stroke fits best, if one is close.
#[must_use]
pub fn recognize(points: &[Offset]) -> Option<ShapeKind> {
    let frame = around(points);
    let diagonal = frame.size.width.hypot(frame.size.height);
    let open = distance(*points.first()?, *points.last()?);
    if frame.size.width.min(frame.size.height) < MIN_SHAPE || open > diagonal * 0.34 {
        return None;
    }
    let raw = resample(points, 48);
    let errors = ShapeKind::ALL.map(|kind| {
        let line = resample(&outline(kind, frame), 96);
        let there: f32 = raw.iter().map(|at| nearest(*at, &line)).sum();
        let back: f32 = line.iter().map(|at| nearest(*at, &raw)).sum();
        (kind, there / 48.0 + back / 96.0)
    });
    let (kind, error) = errors.into_iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
    (error < diagonal * 0.15).then_some(kind)
}

/// Goes back and forth over the same place, the way things are crossed out.
fn is_scribble(points: &[Offset]) -> bool {
    let Size { width, height } = around(points).size;
    let path = resample(points, 60);
    let along = |at: &Offset| if width > height { at.x } else { at.y };
    let every: Vec<_> = path.iter().step_by(3).map(along).collect();
    let steps = every.windows(2).map(|pair| pair[1] - pair[0]);
    let steps: Vec<_> = steps.filter(|step| step.abs() > 0.01).collect();
    let turns = steps.windows(2).filter(|pair| pair[0] * pair[1] < 0.0);
    turns.count() >= 5 && length(points) > width.hypot(height) * 3.0
}

/// The stroke without an arrowhead at its end.
fn without_head(points: &[Offset]) -> &[Offset] {
    let Some(first) = points.first() else {
        return points;
    };
    let away = points.iter().map(|at| distance(*at, *first));
    let far = away.enumerate().max_by(|a, b| a.1.total_cmp(&b.1));
    far.map_or(points, |(index, _)| &points[..=index])
}

impl Shape {
    /// Where a line from the middle of this shape to `to` leaves it.
    fn edge(&self, to: Offset) -> Offset {
        let from = middle(self.frame);
        let (x, y) = (to.x - from.x, to.y - from.y);
        let across = x.abs() / (self.frame.size.width / 2.0).max(1.0);
        let down = y.abs() / (self.frame.size.height / 2.0).max(1.0);
        let out = match self.kind {
            ShapeKind::Box => across.max(down),
            ShapeKind::Circle => across.hypot(down),
            ShapeKind::Diamond | ShapeKind::Triangle => across + down,
        };
        if out <= 0.0 {
            return from;
        }
        let reach = GAP / x.hypot(y).max(1.0) + 1.0 / out;
        from.lerp(&to, reach.min(0.48))
    }
}

impl Sketch {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.shapes.is_empty() && self.links.is_empty() && self.ink.is_empty()
    }

    #[must_use]
    pub fn shape(&self, id: u32) -> Option<&Shape> {
        self.shapes.iter().find(|shape| shape.id == id)
    }

    /// The shape at a place, the last drawn first.
    #[must_use]
    pub fn shape_at(&self, at: Offset) -> Option<&Shape> {
        let mut shapes = self.shapes.iter().rev();
        shapes.find(|shape| shape.frame.contains(at))
    }

    /// Where the arrow of a link starts and ends.
    #[must_use]
    pub fn ends(&self, link: Link) -> Option<[Offset; 2]> {
        let (from, to) = (self.shape(link.from)?, self.shape(link.to)?);
        Some([from.edge(middle(to.frame)), to.edge(middle(from.frame))])
    }

    fn next_id(&self) -> u32 {
        let shapes = self.shapes.iter().map(|shape| shape.id);
        let links = self.links.iter().map(|link| link.id);
        let ink = self.ink.iter().map(|ink| ink.id);
        let last = shapes.chain(links).chain(ink).max();
        last.map_or(0, |id| id.saturating_add(1))
    }

    /// Reads a finished stroke into the drawing. Returns the number of what
    /// it became, if it is something new.
    pub fn add(&mut self, points: &[Offset]) -> Option<u32> {
        if is_scribble(points) && self.erase(around(points)) {
            return None;
        }
        let id = self.next_id();
        if let Some(kind) = recognize(points) {
            self.shapes.push(Shape {
                id,
                kind,
                frame: self.settle(kind, around(points)),
                label: String::new(),
            });
            return Some(id);
        }
        let line = without_head(points);
        let (start, end) = (*line.first()?, *line.last()?);
        if let (Some(from), Some(to)) = (self.near(start), self.near(end))
            && from != to
        {
            let mut links = self.links.iter();
            if links.any(|link| (link.from, link.to) == (from, to)) {
                return None;
            }
            self.links.push(Link { id, from, to });
            return Some(id);
        }
        // A small mark at the tip of an arrow is its head, which it has.
        let mark = around(points);
        let mut tips = self.links.iter().filter_map(|link| self.ends(*link));
        if mark.size.width.max(mark.size.height) < 40.0
            && tips.any(|[_, tip]| distance(tip, middle(mark)) < 26.0)
        {
            return None;
        }
        let straight = distance(start, end) > length(line) * 0.9;
        let points = if straight {
            vec![start, end]
        } else {
            points.to_vec()
        };
        self.ink.push(Ink { id, points });
        Some(id)
    }

    /// Fits a new shape to the grid, and to others that it nearly lines up
    /// with.
    fn settle(&self, kind: ShapeKind, raw: Rect) -> Rect {
        let snap = |length: f32| ((length / GRID).round() * GRID).max(MIN_SHAPE);
        let Size { width, height } = raw.size;
        let even = (width - height).abs() < width.max(height) * 0.22;
        let mut size = if even && kind != ShapeKind::Triangle {
            let side = snap(f32::midpoint(width, height));
            Size::new(side, side)
        } else {
            Size::new(snap(width), snap(height))
        };
        for other in self.shapes.iter().filter(|other| other.kind == kind) {
            if (other.frame.size.width - size.width).abs() < 26.0 {
                size.width = other.frame.size.width;
            }
            if (other.frame.size.height - size.height).abs() < 20.0 {
                size.height = other.frame.size.height;
            }
        }
        let mut at = middle(raw);
        for other in &self.shapes {
            let other = middle(other.frame);
            if (other.x - at.x).abs() < 18.0 {
                at.x = other.x;
            }
            if (other.y - at.y).abs() < 18.0 {
                at.y = other.y;
            }
        }
        let corner = Offset::new(at.x - size.width / 2.0, at.y - size.height / 2.0);
        Rect::from_origin_size(corner, size)
    }

    fn near(&self, point: Offset) -> Option<u32> {
        let away = self.shapes.iter().map(|shape| {
            let line = resample(&outline(shape.kind, shape.frame), 96);
            let inside = shape.frame.contains(point);
            (shape.id, if inside { 0.0 } else { nearest(point, &line) })
        });
        let (id, away) = away.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (away < REACH).then_some(id)
    }

    /// Takes out what has its middle in `area`. Returns whether there was
    /// anything.
    fn erase(&mut self, area: Rect) -> bool {
        let shapes = self.shapes.iter();
        let gone: BTreeSet<_> = shapes
            .filter(|shape| area.contains(middle(shape.frame)))
            .map(|shape| shape.id)
            .chain(self.links.iter().filter_map(|link| {
                let [from, to] = self.ends(*link)?;
                let crossed = area.contains(from.lerp(&to, 0.5));
                crossed.then_some(link.id)
            }))
            .chain(self.ink.iter().filter_map(|ink| {
                let half = resample(&ink.points, 3).get(1).copied()?;
                area.contains(half).then_some(ink.id)
            }))
            .collect();
        self.shapes.retain(|shape| !gone.contains(&shape.id));
        self.links.retain(|link| {
            ![link.id, link.from, link.to]
                .iter()
                .any(|id| gone.contains(id))
        });
        self.ink.retain(|ink| !gone.contains(&ink.id));
        !gone.is_empty()
    }

    fn name_of(&self, id: u32) -> String {
        match self.shape(id) {
            Some(shape) if shape.label.is_empty() => format!("the {}", shape.kind.name()),
            Some(shape) => shape.label.clone(),
            None => String::new(),
        }
    }

    /// The names from a shape on, until the arrows split, end or come back.
    fn flow(&self, start: u32) -> String {
        let mut steps = vec![self.name_of(start)];
        let mut seen = BTreeSet::from([start]);
        let mut at = Some(start);
        while let Some(from) = at.take() {
            let next: Vec<_> = self.links.iter().filter(|link| link.from == from).collect();
            if let [first, others @ ..] = next.as_slice() {
                let names: Vec<_> = next.iter().map(|link| self.name_of(link.to)).collect();
                steps.push(names.join(" or "));
                at = (others.is_empty() && seen.insert(first.to)).then_some(first.to);
            }
        }
        steps.join(" → ")
    }

    /// The drawing in words, following the arrows.
    #[must_use]
    pub fn describe(&self) -> String {
        if self.links.is_empty() {
            let counts = ShapeKind::ALL.into_iter().filter_map(|kind| {
                let shapes = self.shapes.iter().filter(|shape| shape.kind == kind);
                let plural = if kind == ShapeKind::Box { "es" } else { "s" };
                match shapes.count() {
                    0 => None,
                    1 => Some(format!("1 {}", kind.name())),
                    count => Some(format!("{count} {}{plural}", kind.name())),
                }
            });
            return counts.collect::<Vec<_>>().join(", ");
        }
        let starts = self.shapes.iter().map(|shape| shape.id).filter(|id| {
            let mut links = self.links.iter();
            links.any(|link| link.from == *id) && !self.links.iter().any(|link| link.to == *id)
        });
        let mut starts: Vec<_> = starts.collect();
        if starts.is_empty() {
            // All go round: begin anywhere.
            starts.extend(self.links.first().map(|link| link.from));
        }
        let flows: Vec<_> = starts.into_iter().map(|start| self.flow(start)).collect();
        let text = flows.join(", ");
        let mut letters = text.chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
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
