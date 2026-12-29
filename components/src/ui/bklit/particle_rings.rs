//! Rings within each other that form out of particles.

use super::super::{
    drawing::{center, drawing, fade, scatter, square, stroke},
    evilcharts::chart::{color, float, number, swatch},
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    time::Duration,
};

/// How far something is.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub name: String,
    pub value: f32,
    pub goal: f32,
}

impl Goal {
    #[must_use]
    pub fn new(name: impl Into<String>, value: f32, goal: f32) -> Self {
        Self {
            name: name.into(),
            value,
            goal,
        }
    }

    /// From 0 to 1.
    fn share(&self) -> f32 {
        let share = self.value / self.goal;
        if share.is_finite() {
            share.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// The first ring is the outer one. They form when they first appear; give
/// them another key to see it again.
#[derive(Clone, Debug)]
pub struct ParticleRings {
    label: String,
    goals: Rc<[Goal]>,
    size: f32,
}

impl ParticleRings {
    /// `label` says what the rings show, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, goals: impl IntoIterator<Item = Goal>) -> Self {
        Self {
            label: label.into(),
            goals: goals.into_iter().collect(),
            size: 200.0,
        }
    }

    /// The width of the rings. Defaults to 200.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let goals = self.goals.iter().enumerate();
        let rings: Rc<[(f32, Color)]> = goals
            .map(|(place, goal)| (goal.share(), color(theme, place)))
            .collect();
        let (size, rest) = (Size::new(self.size, self.size), theme.muted);
        let rings = glide(0.0, 1.0, Duration::from_millis(2200), move |time| {
            let rings = Rings {
                rings: Rc::clone(&rings),
                rest,
                time,
            };
            drawing(size, rings, draw)
        });
        let small = Theme::small(theme.muted_foreground);
        let names = self.goals.iter().enumerate().map(|(place, goal)| {
            let reached = format!("{} of {}", number(goal.value), number(goal.goal));
            let texts = Column::new([
                Text::new(goal.name.clone()).style(Theme::label(theme.foreground)),
                Text::new(reached).style(small.clone()),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
            Row::new([swatch(color(theme, place)), texts.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(10.0)
        });
        let names = Column::new(names)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        let said = self.goals.iter().map(|goal| {
            format!(
                "{}: {} of {}",
                goal.name,
                number(goal.value),
                number(goal.goal)
            )
        });
        let chart = Wrap::new([rings, names.into()])
            .spacing(28.0)
            .run_spacing(16.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(said.collect::<Vec<_>>().join("; "))
            .into()
    }
}

#[derive(PartialEq)]
struct Rings {
    rings: Rc<[(f32, Color)]>,
    rest: Color,
    /// From 0 to 1.
    time: f32,
}

fn draw(rings: &Rings, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let count = float(rings.rings.len().max(1));
    let step = (size.width * 0.36 / count).min(size.width * 0.11);
    let thick = step * 0.72;
    for (place, (share, color)) in rings.rings.iter().enumerate() {
        let radius = float(place).mul_add(-step, (size.width - thick) / 2.0);
        if radius <= thick / 2.0 {
            break;
        }
        canvas.draw_circle(middle, radius, &stroke(rings.rest, thick));
        // Each starts a little after the one around it.
        let late = float(place) / count * 0.25;
        let time = ((rings.time - late) / 0.75).clamp(0.0, 1.0);
        let grown = (time / 0.7).min(1.0);
        let front = 1.0 - (1.0 - grown).powi(3);
        let sweep = share * front * TAU;
        if sweep > 0.0 {
            let area = square(middle, radius);
            canvas.draw_arc(area, -FRAC_PI_2, sweep, false, &stroke(*color, thick));
        }
        if time < 1.0 {
            for particle in 0..260_u16 {
                let seed = u16::try_from(place).unwrap_or_default().wrapping_mul(997);
                let random =
                    |salt: u16| scatter(seed.wrapping_add(particle.wrapping_mul(13)) ^ salt);
                let part = random(0x31);
                // The ring gets here at this time.
                let due = (1.0 - (1.0 - part).cbrt()) * 0.7;
                let left = (due - time) / 0.3;
                let light = if left > 0.0 {
                    (1.0 - left).max(0.0)
                } else {
                    left.mul_add(3.0, 1.0).max(0.0)
                };
                if light <= 0.01 {
                    continue;
                }
                let away = left.max(0.0);
                let far = away * away * random(0x55).mul_add(80.0, 20.0);
                let angle = away.mul_add(0.9, (part * share).mul_add(TAU, -FRAC_PI_2));
                let across = (random(0x17) - 0.5) * thick;
                let (sin, cos) = angle.sin_cos();
                let reach = radius + across + far;
                let at = Offset::new(cos.mul_add(reach, middle.x), sin.mul_add(reach, middle.y));
                let own = color.lerp_unclamped(Color::WHITE, random(0x7b) * 0.6);
                let dot = random(0x2d).mul_add(1.1, 0.7);
                canvas.draw_circle(at, dot, &Paint::new().color(fade(own, light)));
            }
        }
    }
}

impl From<ParticleRings> for Widget {
    fn from(value: ParticleRings) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
