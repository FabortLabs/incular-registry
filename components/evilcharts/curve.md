# Curve

How a line gets from one value to the next.

```sh
cargo incular add evilcharts/curve
```

- Works with incular 0.1.6

## ui/evilcharts/curve.rs

```rust
//! How a line gets from one value to the next.

use incular::{painting::PathBuilder, prelude::*};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Curve {
    #[default]
    Straight,
    /// Level at each value.
    Smooth,
    /// As round as it can be without going past a value.
    Monotone,
    /// Level all the way, with a jump in the middle.
    Step,
}

/// A piece of a line, without where it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Line(Offset),
    Bend([Offset; 3]),
}

/// A line through `points`.
#[must_use]
pub fn trace(points: &[Offset], curve: Curve) -> PathBuilder {
    let mut path = Path::builder();
    if let Some(first) = points.first() {
        path.move_to(*first);
    }
    follow(&mut path, points, curve);
    path
}

/// Goes on from the first of `points` to the others.
pub fn follow(path: &mut PathBuilder, points: &[Offset], curve: Curve) {
    for piece in pieces(points, curve) {
        match piece {
            Piece::Line(to) => path.line_to(to),
            Piece::Bend([near, far, to]) => path.cubic_to(near, far, to),
        };
    }
}

/// The same as [`trace`], in straight pieces.
#[must_use]
pub fn sampled(points: &[Offset], curve: Curve) -> Vec<Offset> {
    const PARTS: u8 = 16;
    let mut samples: Vec<Offset> = points.first().copied().into_iter().collect();
    for piece in pieces(points, curve) {
        match piece {
            Piece::Line(to) => samples.push(to),
            Piece::Bend([near, far, to]) => {
                let Some(from) = samples.last().copied() else {
                    continue;
                };
                samples.extend((1..=PARTS).map(|part| {
                    let t = f32::from(part) / f32::from(PARTS);
                    let [a, b, c] = [from.lerp(&near, t), near.lerp(&far, t), far.lerp(&to, t)];
                    a.lerp(&b, t).lerp(&b.lerp(&c, t), t)
                }));
            }
        }
    }
    samples
}

fn pieces(points: &[Offset], curve: Curve) -> Vec<Piece> {
    let slopes = if curve == Curve::Monotone {
        slopes(points)
    } else {
        Vec::new()
    };
    let mut pieces = Vec::new();
    for (index, pair) in points.windows(2).enumerate() {
        let [from, to] = pair else { continue };
        let middle = f32::midpoint(from.x, to.x);
        let (near, far) = (Offset::new(middle, from.y), Offset::new(middle, to.y));
        match curve {
            Curve::Straight => pieces.push(Piece::Line(*to)),
            Curve::Smooth => pieces.push(Piece::Bend([near, far, *to])),
            Curve::Step => pieces.extend([near, far, *to].map(Piece::Line)),
            Curve::Monotone => {
                let third = (to.x - from.x) / 3.0;
                let slope = |at: usize| slopes.get(at).copied().unwrap_or_default();
                let near = Offset::new(from.x + third, slope(index).mul_add(third, from.y));
                let far = Offset::new(to.x - third, slope(index + 1).mul_add(-third, to.y));
                pieces.push(Piece::Bend([near, far, *to]));
            }
        }
    }
    pieces
}

/// How steep the line is at each point: level where it turns around, so that
/// it stays between the values. After Steffen, 1990.
fn slopes(points: &[Offset]) -> Vec<f32> {
    let steps: Vec<(f32, f32)> = points
        .windows(2)
        .filter_map(|pair| {
            let [from, to] = pair else { return None };
            // Below 0 where the line goes back.
            let width = to.x - from.x;
            (width.abs() > f32::EPSILON).then_some((width, (to.y - from.y) / width))
        })
        .collect();
    let inner = steps.windows(2).filter_map(|pair| {
        let [(before, left), (after, right)] = pair else {
            return None;
        };
        if left * right <= 0.0 {
            return Some(0.0);
        }
        let even = left.mul_add(*after, right * before) / (before + after);
        let most = left.abs().min(right.abs()).min(even.abs() / 2.0);
        Some(2.0 * most * left.signum())
    });
    let mut slopes: Vec<f32> = inner.collect();
    let end = |step: Option<&(f32, f32)>, next: Option<&f32>| {
        let slope = step.map_or(0.0, |(_, slope)| *slope);
        next.map_or(slope, |next| 3.0_f32.mul_add(slope, -next) / 2.0)
    };
    let first = end(steps.first(), slopes.first());
    let last = end(steps.last(), slopes.last());
    slopes.insert(0, first);
    slopes.push(last);
    slopes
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
