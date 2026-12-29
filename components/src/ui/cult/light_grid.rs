//! A curved grid with lights that run along its lines.

use super::super::{
    drawing::{fade, filling, scatter, stroke},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// As large as its parent. It is only decoration.
#[derive(Clone, Debug)]
pub struct LightGrid {
    colors: Rc<[Color]>,
    lines: u8,
    bulge: f32,
}

impl Default for LightGrid {
    fn default() -> Self {
        Self {
            colors: [0xff_4d_6d, 0xf5_a5_24, 0x3b_82_f6, 0x22_c5_5e]
                .map(hex)
                .into(),
            lines: 9,
            bulge: 0.35,
        }
    }
}

impl LightGrid {
    /// Of the lights, which take turns.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// How many lines there are each way. Defaults to 9.
    #[must_use]
    pub fn lines(mut self, lines: u8) -> Self {
        self.lines = lines.clamp(2, 40);
        self
    }

    /// How round it is: 0 is flat. Defaults to 0.35.
    #[must_use]
    pub const fn bulge(mut self, bulge: f32) -> Self {
        self.bulge = bulge.clamp(0.0, 0.8);
        self
    }
}

#[derive(PartialEq)]
struct Look {
    colors: Rc<[Color]>,
    lines: u8,
    bulge: f32,
    line: Color,
    phase: f32,
}

impl Look {
    /// The point `along` a line, both from 0 to 1.
    fn point(&self, line: f32, along: f32, upright: bool, size: Size) -> Offset {
        let (x, y) = if upright {
            (line, along)
        } else {
            (along, line)
        };
        let (x, y) = (x.mul_add(2.0, -1.0), y.mul_add(2.0, -1.0));
        // What is in the middle comes closer.
        let far = x.mul_add(x, y * y).min(2.0);
        let near = far.mul_add(-self.bulge / 2.0, 1.0 + self.bulge);
        Offset::new(
            (x * near).mul_add(0.5, 0.5) * size.width,
            (y * near).mul_add(0.5, 0.5) * size.height,
        )
    }
}

fn draw(look: &Look, canvas: &mut Canvas, size: Size) {
    /// How many pieces a curve is made of.
    const PIECES: u8 = 24;
    let thin = stroke(look.line, 1.0);
    let place = |line: u8| f32::from(line) / f32::from(look.lines - 1);
    for upright in [false, true] {
        for line in 0..look.lines {
            let mut path = Path::builder();
            for piece in 0..=PIECES {
                let along = f32::from(piece) / f32::from(PIECES);
                let point = look.point(place(line), along, upright, size);
                if piece == 0 {
                    path.move_to(point);
                } else {
                    path.line_to(point);
                }
            }
            canvas.draw_path(path.build().into(), &thin, FillRule::NonZero);
        }
    }
    let count = u16::from(look.lines);
    for (index, color) in (0_u16..).zip(look.colors.iter().chain(look.colors.iter())) {
        light(look, index, count, *color, canvas, size);
    }
}

/// A light with a tail that gets thinner.
fn light(look: &Look, index: u16, count: u16, color: Color, canvas: &mut Canvas, size: Size) {
    const TAIL: u8 = 26;
    let [turn, speed] = [0, 1].map(|part| scatter(index * 2 + part));
    // Whole rounds, so that it ends where it starts.
    let rounds = if speed > 0.5 { 3.0 } else { 2.0 };
    let head = look.phase.mul_add(rounds, turn).fract().mul_add(1.5, -0.25);
    let line = (index * 5 + 2) % count;
    let line = f32::from(line) / f32::from(count - 1);
    let upright = index % 2 == 1;
    for piece in 0..TAIL {
        let part = f32::from(piece) / f32::from(TAIL);
        let at = |back: f32| back.mul_add(-0.22, head);
        let (from, to) = (at(part), at(part + 1.0 / f32::from(TAIL)));
        if to < 0.0 || from > 1.0 {
            continue;
        }
        let (from, to) = (from.min(1.0), to.max(0.0));
        let paint = stroke(fade(color, (1.0 - part).powi(2)), 2.0);
        canvas.draw_line(
            look.point(line, from, upright, size),
            look.point(line, to, upright, size),
            &paint,
        );
    }
}

impl From<LightGrid> for Widget {
    fn from(value: LightGrid) -> Self {
        Builder::new(move |context| {
            let line = fade(Theme::of(context).foreground, 0.12);
            let own = value.clone();
            let grid = Looping::new(Duration::from_secs(9), move |phase| {
                let look = Look {
                    colors: Rc::clone(&own.colors),
                    lines: own.lines,
                    bulge: own.bulge,
                    line,
                    phase,
                };
                filling(look, draw)
            });
            ExcludeSemantics::new(ClipRect::new(grid)).into()
        })
        .into()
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
