# Animated beam

Things joined by lines, with light that travels from one to the other.

```sh
cargo incular add magicui/animated_beam
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{
    icons::lucide, magicui::animated_beam::{AnimatedBeam, Beam},
    theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

fn thing(icon: Vector) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(48.0)
            .height(48.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(vector(icon, 20.0, theme.foreground))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    AnimatedBeam::new(
        [
            (Alignment::new(-0.8, -0.7), thing(lucide::FILE)),
            (Alignment::new(-0.8, 0.0), thing(lucide::MAP)),
            (Alignment::new(-0.8, 0.7), thing(lucide::CHART_LINE)),
            (Alignment::new(0.0, 0.0), thing(lucide::BOT)),
            (Alignment::new(0.8, 0.0), thing(lucide::USERS)),
        ],
        [
            Beam::new(0, 3).curve(30.0),
            Beam::new(1, 3).delay(0.2),
            Beam::new(2, 3).curve(-30.0).delay(0.4),
            Beam::new(3, 4).delay(0.6),
        ],
    )
    .into()
}
```

Its icons: `cargo incular add icons/lucide/bot icons/lucide/chart-line icons/lucide/file icons/lucide/map icons/lucide/users`

## Examples

### There and back

```rust
use crate::ui::{
    icons::lucide, magicui::animated_beam::{AnimatedBeam, Beam},
    theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

fn thing(icon: Vector) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(48.0)
            .height(48.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(vector(icon, 20.0, theme.foreground))
            .into()
    })
    .into()
}

pub fn both_ways() -> Widget {
    AnimatedBeam::new(
        [
            (Alignment::new(-0.7, 0.0), thing(lucide::USERS)),
            (Alignment::new(0.7, 0.0), thing(lucide::BOT)),
        ],
        [
            Beam::new(0, 1).curve(28.0),
            Beam::new(1, 0).curve(-28.0).delay(0.5),
        ],
    )
    .into()
}
```

Its icons: `cargo incular add icons/lucide/bot icons/lucide/users`

## ui/magicui/animated_beam.rs

```rust
//! Things joined by lines, with light that travels from one to the other.

use super::super::{
    drawing::{fade, filling, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{rc::Rc, sync::Arc, time::Duration};

/// A line between two of the things.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    from: usize,
    to: usize,
    curve: f32,
    delay: f32,
    colors: [Color; 2],
}

impl Beam {
    /// The numbers of the things, counted from 0. The light goes from the
    /// first one to the second.
    #[must_use]
    pub const fn new(from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            curve: 0.0,
            delay: 0.0,
            colors: [hex(0xff_aa_40), hex(0x9c_40_ff)],
        }
    }

    /// How far the middle of the line is bent up, or down if it is negative.
    #[must_use]
    pub const fn curve(mut self, distance: f32) -> Self {
        self.curve = distance;
        self
    }

    /// Starts the light later, by a part of the period from 0 to 1.
    #[must_use]
    pub const fn delay(mut self, part: f32) -> Self {
        self.delay = part;
        self
    }

    /// The colours of the light's head and tail.
    #[must_use]
    pub const fn colors(mut self, head: Color, tail: Color) -> Self {
        self.colors = [head, tail];
        self
    }
}

/// Fills its parent, which must bound it.
#[derive(Clone)]
pub struct AnimatedBeam {
    things: Rc<[(Alignment, Widget)]>,
    beams: Rc<[Beam]>,
    period: Duration,
}

impl AnimatedBeam {
    /// `things` have a place each: [`Alignment::CENTER_LEFT`] puts the middle
    /// of a thing on the left edge, so leave some space around.
    #[must_use]
    pub fn new(
        things: impl IntoIterator<Item = (Alignment, Widget)>,
        beams: impl IntoIterator<Item = Beam>,
    ) -> Self {
        Self {
            things: things.into_iter().collect(),
            beams: beams.into_iter().collect(),
            period: Duration::from_secs(4),
        }
    }

    /// How long a light takes to come back.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Lines {
    phase: f32,
    places: Rc<[Alignment]>,
    beams: Rc<[Beam]>,
    line: Color,
}

fn place(at: Alignment, size: Size) -> Offset {
    Offset::new(
        f32::midpoint(at.x, 1.0) * size.width,
        f32::midpoint(at.y, 1.0) * size.height,
    )
}

fn draw(lines: &Lines, canvas: &mut Canvas, size: Size) {
    /// The light fades out in this many pieces.
    const PIECES: u8 = 20;
    for beam in lines.beams.iter() {
        let ends = [beam.from, beam.to].map(|thing| lines.places.get(thing).copied());
        let [Some(from), Some(to)] = ends else {
            continue;
        };
        let (from, to) = (place(from, size), place(to, size));
        let middle = from.lerp(&to, 0.5);
        let mut path = Path::builder();
        path.move_to(from);
        path.quadratic_to(
            Offset::new(middle.x, beam.curve.mul_add(-2.0, middle.y)),
            to,
        );
        let path = Arc::new(path.build());
        canvas.draw_path(path.clone(), &stroke(lines.line, 2.0), FillRule::NonZero);
        let Some(way) = path.compute_metrics(false).next() else {
            continue;
        };
        let length = way.length();
        let light = length * 0.35;
        let head = (lines.phase - beam.delay).rem_euclid(1.0) * (length + light);
        for piece in 0..PIECES {
            let [start, end] = [piece, piece + 1]
                .map(|piece| (f32::from(piece) / f32::from(PIECES)).mul_add(light, head - light));
            let (start, end) = (start.max(0.0), end.min(length));
            if end > start {
                let share = f32::from(piece) / f32::from(PIECES);
                let color = beam.colors[1].lerp_unclamped(beam.colors[0], share);
                let piece = Arc::new(way.extract_path(start, end, true));
                canvas.draw_path(piece, &stroke(fade(color, share), 2.0), FillRule::NonZero);
            }
        }
    }
}

impl From<AnimatedBeam> for Widget {
    fn from(value: AnimatedBeam) -> Self {
        Builder::new(move |context| {
            let line = Theme::of(context).border;
            let places: Rc<[Alignment]> = value.things.iter().map(|(place, _)| *place).collect();
            let beams = value.beams.clone();
            let lines = Looping::new(value.period, move |phase| {
                let lines = Lines {
                    phase,
                    places: places.clone(),
                    beams: beams.clone(),
                    line,
                };
                filling(lines, draw)
            });
            let things = value.things.iter().map(|(place, thing)| {
                // A box without a size puts the middle of the thing there.
                let point = OverflowBox::new(thing.clone())
                    .min_width(0.0)
                    .max_width(f32::INFINITY)
                    .min_height(0.0)
                    .max_height(f32::INFINITY);
                let point = SizedBox::new().width(0.0).height(0.0).child(point);
                Positioned::fill(Align::new(*place, point)).into()
            });
            let layers = std::iter::once(Positioned::fill(lines).into()).chain(things);
            Stack::new(layers.collect::<Vec<Self>>()).into()
        })
        .into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
