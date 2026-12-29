//! A line that a swarm of glowing particles draws.

use super::super::{
    drawing::{fade, filling, scatter, stroke},
    evilcharts::{
        chart::{Scale, float, number},
        curve::{Curve, sampled},
        frame::{Detail, Frame, grid},
    },
    motion::glide,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// How the line comes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Arrival {
    /// Particles swirl in from around it and become the line.
    #[default]
    Swarm,
    /// Its end leaves a tail of embers behind.
    Comet,
    /// Its end leaves dust that rises and twinkles.
    Stardust,
}

/// It is drawn when it first appears; give it another key to draw it again.
/// Who prefers less motion sees the finished line at once.
#[derive(Clone, Debug)]
pub struct ParticleLine {
    label: String,
    names: Rc<[String]>,
    values: Rc<[f32]>,
    arrival: Arrival,
    colors: [Color; 4],
    duration: Duration,
}

impl ParticleLine {
    /// `label` says what the chart shows, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        values: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let values = values.into_iter();
        let (names, values): (Vec<String>, Vec<f32>) = values
            .map(|(name, value)| (name.into(), if value.is_finite() { value } else { 0.0 }))
            .unzip();
        Self {
            label: label.into(),
            names: names.into(),
            values: values.into(),
            arrival: Arrival::Swarm,
            // Molten gold.
            colors: [0xc8_89_1a, 0xff_d4_5e, 0xf2_a9_1f, 0xff_e9_a3].map(hex),
            duration: Duration::from_millis(2400),
        }
    }

    #[must_use]
    pub const fn arrival(mut self, arrival: Arrival) -> Self {
        self.arrival = arrival;
        self
    }

    /// The line and its particles go through these. Defaults to gold.
    #[must_use]
    pub const fn colors(mut self, colors: [Color; 4]) -> Self {
        self.colors = colors;
        self
    }

    /// Until the last particle is gone. Defaults to 2.4 seconds.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    fn build(&self, theme: Theme) -> Frame {
        let scale = Scale::around(self.values.iter().copied());
        let spoken = self.names.iter().zip(&*self.values);
        let spoken = spoken.map(|(name, value)| format!("{name}: {}", number(*value)));
        let (own, values, mark) = (self.clone(), Rc::clone(&self.values), self.colors[0]);
        Frame {
            label: self.label.clone(),
            spoken: spoken.collect::<Vec<_>>().join("; "),
            categories: Rc::clone(&self.names),
            scale,
            legend: None,
            marks: Rc::new(move |hovered| {
                let own = own.clone();
                glide(0.0, 1.0, own.duration, move |time| {
                    let scene = Scene {
                        values: Rc::clone(&own.values),
                        arrival: own.arrival,
                        colors: own.colors,
                        scale,
                        hovered,
                        time,
                        border: theme.border,
                        surface: theme.background,
                    };
                    filling(scene, draw)
                })
            }),
            details: Rc::new(move |index| {
                vec![Detail {
                    color: Some(mark),
                    name: "Value".into(),
                    value: number(values.get(index).copied().unwrap_or_default()),
                }]
            }),
        }
    }
}

#[derive(PartialEq)]
struct Scene {
    values: Rc<[f32]>,
    arrival: Arrival,
    colors: [Color; 4],
    scale: Scale,
    hovered: Option<usize>,
    /// From 0 to 1.
    time: f32,
    border: Color,
    surface: Color,
}

impl Scene {
    /// The colour of a part of the line, from 0 to 1.
    fn color(&self, part: f32) -> Color {
        let at = part.rem_euclid(1.0) * 4.0;
        let (mut from, mut start) = (0, 0.0);
        while from < 3 && start + 1.0 <= at {
            from += 1;
            start += 1.0;
        }
        self.colors[from].lerp_unclamped(self.colors[(from + 1) % 4], at - start)
    }
}

/// A line that can be asked for the point at a part of its length.
struct Track {
    points: Vec<(f32, Offset)>,
    length: f32,
}

impl Track {
    fn new(points: Vec<Offset>) -> Self {
        let mut length = 0.0;
        let mut last: Option<Offset> = None;
        let points = points.into_iter().map(|point| {
            if let Some(last) = last.replace(point) {
                length += (point.x - last.x).hypot(point.y - last.y);
            }
            (length, point)
        });
        let points = points.collect();
        Self { points, length }
    }

    fn at(&self, part: f32) -> Offset {
        let far = part.clamp(0.0, 1.0) * self.length;
        let next = self.points.partition_point(|(reach, _)| *reach < far);
        let (Some((end, to)), Some((start, from))) = (
            self.points.get(next).or_else(|| self.points.last()),
            self.points.get(next.saturating_sub(1)),
        ) else {
            return Offset::ZERO;
        };
        from.lerp(
            to,
            ((far - start) / (end - start).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0),
        )
    }
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    /// The part of the time in which the line is drawn.
    const DRAWN: f32 = 0.6;
    grid(canvas, size, scene.scale, scene.border);
    let band = size.width / float(scene.values.len().max(1));
    let points = scene.values.iter().enumerate().map(|(at, value)| {
        let y = (1.0 - scene.scale.share(*value)) * size.height;
        Offset::new((float(at) + 0.5) * band, y)
    });
    let points: Vec<Offset> = points.collect();
    let track = Track::new(sampled(&points, Curve::Monotone));
    if track.length <= 0.0 {
        return;
    }
    // Slow at both ends.
    let eased = |at: f32| at * at * 2.0f32.mul_add(-at, 3.0);
    let front = eased((scene.time / DRAWN).min(1.0));
    line(scene, &track, canvas, front);
    if scene.time < 1.0 {
        for particle in 0..700_u16 {
            let random = |salt: u16| scatter(particle.wrapping_mul(13) ^ salt);
            let part = random(0x31);
            let color = scene.color(part.mul_add(2.0, random(0x1f) * 0.3));
            let landing = track.at(part);
            // How long before the line is here, or since, as a part of the time.
            let when = arrival(part).mul_add(-DRAWN, scene.time);
            let (at, light) = match scene.arrival {
                Arrival::Swarm => swarm(when, landing, &random),
                Arrival::Comet => ember(when, landing, &random),
                Arrival::Stardust => dust(when, landing, &random),
            };
            if light > 0.01 {
                let radius = random(0x7b).mul_add(1.1, 0.7);
                canvas.draw_circle(
                    at,
                    radius * 2.6,
                    &Paint::new().color(fade(color, light * 0.18)),
                );
                canvas.draw_circle(at, radius, &Paint::new().color(fade(color, light)));
            }
        }
    }
    if let Some(point) = scene.hovered.and_then(|at| points.get(at)) {
        canvas.draw_circle(*point, 6.0, &Paint::new().color(scene.surface));
        canvas.draw_circle(*point, 4.0, &Paint::new().color(scene.colors[0]));
    }
}

/// When the line, which is slow at both ends, gets to a part of its length.
fn arrival(part: f32) -> f32 {
    (2.0f32.mul_add(-part, 1.0).clamp(-1.0, 1.0).asin() / 3.0)
        .sin()
        .mul_add(-1.0, 0.5)
}

/// Turns in from a wide circle, and goes out once it is there.
fn swarm(when: f32, landing: Offset, random: &impl Fn(u16) -> f32) -> (Offset, f32) {
    const FLIGHT: f32 = 0.35;
    if when > 0.0 {
        return (landing, 1.0 - when / 0.12);
    }
    let left = -when / FLIGHT;
    if left > 1.0 {
        return (landing, 0.0);
    }
    let far = left * left * random(0x55).mul_add(90.0, 30.0);
    let angle = random(0x2d).mul_add(TAU, left * 2.4);
    let (sin, cos) = angle.sin_cos();
    let at = Offset::new(
        cos.mul_add(far, landing.x),
        sin.mul_add(far * 0.8, landing.y),
    );
    (at, (1.0 - left).sqrt())
}

/// Falls behind the end of the line.
fn ember(when: f32, landing: Offset, random: &impl Fn(u16) -> f32) -> (Offset, f32) {
    let life = random(0x55).mul_add(0.3, 0.1);
    let age = when / life;
    if !(0.0..1.0).contains(&age) {
        return (landing, 0.0);
    }
    let aside = random(0x2d) - 0.5;
    let at = Offset::new(
        (age * 46.0).mul_add(-random(0x63), landing.x),
        (age * 34.0).mul_add(aside, (age * age).mul_add(26.0, landing.y)),
    );
    (at, 1.0 - age)
}

/// Rises slowly and twinkles.
fn dust(when: f32, landing: Offset, random: &impl Fn(u16) -> f32) -> (Offset, f32) {
    let life = random(0x55).mul_add(0.25, 0.15);
    let age = when / life;
    if !(0.0..1.0).contains(&age) {
        return (landing, 0.0);
    }
    let sway = (age.mul_add(5.0, random(0x2d) * TAU)).sin() * 5.0;
    let at = Offset::new(
        landing.x + sway,
        (age * -52.0).mul_add(random(0x63), landing.y),
    );
    let twinkle = age
        .mul_add(40.0, random(0x11) * TAU)
        .sin()
        .mul_add(0.4, 0.6);
    (at, (1.0 - age) * twinkle)
}

/// The part of the line that is there, brighter where it was just drawn.
fn line(scene: &Scene, track: &Track, canvas: &mut Canvas, front: f32) {
    const PARTS: usize = 90;
    let glow = ((scene.time - 0.6) / 0.4)
        .clamp(0.0, 1.0)
        .mul_add(-0.6, 1.0);
    let mut from = track.at(0.0);
    for part in 1..=PARTS {
        let end = float(part) / float(PARTS);
        let to = track.at(end.min(front));
        let color = scene.color(end * 2.0);
        canvas.draw_line(from, to, &stroke(fade(color, 0.16 * glow), 9.0));
        canvas.draw_line(from, to, &stroke(color, 2.5));
        if scene.time < 1.0 {
            let fresh = (front - end).abs().mul_add(-6.0, 1.0);
            canvas.draw_line(from, to, &stroke(fade(Color::WHITE, fresh * 0.8), 2.5));
        }
        from = to;
        if end >= front {
            break;
        }
    }
}

impl From<ParticleLine> for Widget {
    fn from(value: ParticleLine) -> Self {
        Builder::new(move |context| value.build(Theme::of(context)).into()).into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
