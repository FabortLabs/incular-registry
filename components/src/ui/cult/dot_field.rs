//! Dots over drifting colours. Waves run through them from the pointer.

use super::super::{
    drawing::{fade, filling, middles},
    motion::Looping,
    pointer::following,
    theme::{Theme, hex},
};
use incular::{
    painting::{ClipOp, GradientStops, RadialGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// As large as its parent, for behind a page. It is only decoration.
#[derive(Clone)]
pub struct DotField {
    child: Widget,
    gap: f32,
    dot: f32,
    wave: f32,
    reach: f32,
    colors: Rc<[Color]>,
    ink: Option<Color>,
}

impl DotField {
    /// `child` goes over the dots.
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            gap: 18.0,
            dot: 1.5,
            wave: 10.0,
            reach: 160.0,
            colors: [0xf4_72_b6, 0x81_8c_f8, 0x34_d3_99].map(hex).into(),
            ink: None,
        }
    }

    /// Between two dots. Defaults to 18.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(6.0);
        self
    }

    /// The radius of a dot. Defaults to 1.5.
    #[must_use]
    pub const fn dot(mut self, dot: f32) -> Self {
        self.dot = dot;
        self
    }

    /// How far the waves move a dot, and how far they reach. Defaults to 10
    /// and 160.
    #[must_use]
    pub const fn wave(mut self, height: f32, reach: f32) -> Self {
        self.wave = height;
        self.reach = reach.max(1.0);
        self
    }

    /// What drifts behind the dots. Without any there are only dots.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// Of the dots. Defaults to the text colour of the theme.
    #[must_use]
    pub const fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let own = self.clone();
        let ink = self.ink.unwrap_or(theme.foreground);
        following(move |at| {
            let (own, child) = (own.clone(), own.child.clone());
            let field = Looping::new(Duration::from_secs(16), move |phase| {
                let field = Field {
                    gap: own.gap,
                    dot: own.dot,
                    wave: own.wave,
                    reach: own.reach,
                    colors: Rc::clone(&own.colors),
                    ink,
                    at,
                    phase,
                };
                filling(field, draw)
            });
            Stack::new([
                Widget::from(Positioned::fill(IgnorePointer::new(field))),
                Positioned::fill(child).into(),
            ])
            .into()
        })
    }
}

#[derive(PartialEq)]
struct Field {
    gap: f32,
    dot: f32,
    wave: f32,
    reach: f32,
    colors: Rc<[Color]>,
    ink: Color,
    at: Option<Offset>,
    phase: f32,
}

fn draw(field: &Field, canvas: &mut Canvas, size: Size) {
    canvas.save();
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.clip_rect(all, ClipOp::Intersect, true);
    let turned = field.phase * TAU;
    let radius = size.width.max(size.height) * 0.5;
    let mut place = 0.0_f32;
    for color in field.colors.iter() {
        // Each on its own way, which ends where it starts.
        let (sin, cos) = place.mul_add(2.1, turned).sin_cos();
        let at = Offset::new(
            cos.mul_add(0.34, 0.5) * size.width,
            sin.mul_add(0.9, 0.1).mul_add(0.36, 0.5) * size.height,
        );
        let light = GradientStops::even(&[fade(*color, 0.3), fade(*color, 0.0)]);
        let light = Paint::new().brush(RadialGradient::new(at, radius, light));
        canvas.draw_circle(at, radius, &light);
        place += 1.0;
    }
    for y in middles(size.height, field.gap) {
        for x in middles(size.width, field.gap) {
            let mut at = Offset::new(x, y);
            let (mut light, mut dot) = (0.28, field.dot);
            if let Some(pointer) = field.at {
                let (away, down) = (x - pointer.x, y - pointer.y);
                let far = away.hypot(down);
                let near = 1.0 - far / field.reach;
                if near > 0.0 {
                    // 20 waves in one round of the colours.
                    let wave = far.mul_add(0.05, turned * -20.0).sin() * near * field.wave;
                    let far = far.max(1.0);
                    at = Offset::new((away / far).mul_add(wave, x), (down / far).mul_add(wave, y));
                    light = near.mul_add(0.6, light);
                    dot *= near.mul_add(0.9, 1.0);
                }
            }
            canvas.draw_circle(at, dot, &Paint::new().color(fade(field.ink, light)));
        }
    }
    canvas.restore();
}

impl From<DotField> for Widget {
    fn from(value: DotField) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
