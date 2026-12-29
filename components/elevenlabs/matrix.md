# Matrix

A board of round lights: numbers, small animations and levels.

```sh
cargo incular add elevenlabs/matrix
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::elevenlabs::matrix::{Matrix, Pattern};
use incular::prelude::*;

pub fn preview() -> Widget {
    let moving = |name: &str, pattern| Matrix::moving(name, pattern).dot(8.0);
    Wrap::new([
        moving("Loading", Pattern::Loader),
        moving("A pulse", Pattern::Pulse),
        moving("A wave", Pattern::Wave),
        moving("A snake", Pattern::Snake),
    ])
    .spacing(28.0)
    .run_spacing(28.0)
    .into()
}
```

## Examples

### Numbers

Digits, colons and spaces, such as the time.

```rust
use crate::ui::{
    elevenlabs::matrix::{Lights, Matrix},
    now::now, theme::hex,
};
use incular::prelude::*;

pub fn numbers() -> Widget {
    now(|now| {
        let minutes = now.local().rem_euclid(86_400) / 60;
        let time = format!("{:02}:{:02}", minutes / 60, minutes % 60);
        Matrix::new(time.clone(), Lights::number(&time))
            .color(hex(0xf9_73_17))
            .into()
    })
}
```

### Levels

Your audio code says how loud each column is.

```rust
use crate::ui::{
    elevenlabs::matrix::{Lights, Matrix},
    theme::hex, timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn levels() -> Widget {
    let levels = Signal::new(vec![0.6; 14]);
    let shown = levels.clone();
    let board = Builder::new(move |_| {
        Matrix::new("How loud it is", Lights::levels(&shown.get(), 7))
            .color(hex(0x22_c5_5e))
            .into()
    });
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.1);
        let time = time.get_untracked();
        let level = |band: u8| {
            let band = f32::from(band);
            let wave = band.mul_add(1.3, time * 6.0).sin() * band.mul_add(-0.7, time * 2.9).cos();
            wave.mul_add(0.45, 0.5)
        };
        levels.set((0..14).map(level).collect());
    };
    every(Duration::from_millis(100), Signal::new(true), listen, board)
}
```

## ui/elevenlabs/matrix.rs

```rust
//! A board of round lights: numbers, small animations and levels.

use super::super::{
    drawing::{drawing, fade},
    motion::{Looping, step},
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// How bright each light is, from 0 to 1, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Lights {
    columns: u16,
    rows: u16,
    light: Vec<f32>,
}

impl Lights {
    /// All dark.
    #[must_use]
    pub fn new(columns: u16, rows: u16) -> Self {
        let count = usize::from(columns) * usize::from(rows);
        Self {
            columns,
            rows,
            light: vec![0.0; count],
        }
    }

    /// Lights from text: `#` is one, and anything else is dark.
    #[must_use]
    pub fn from_rows(rows: &[&str]) -> Self {
        let wide = rows.iter().map(|row| row.chars().count()).max();
        let count = |count: usize| u16::try_from(count).unwrap_or(u16::MAX);
        let mut lights = Self::new(count(wide.unwrap_or(0)), count(rows.len()));
        for (y, row) in (0..).zip(rows) {
            for (x, _) in (0..).zip(row.chars()).filter(|(_, letter)| *letter == '#') {
                lights.set(x, y, 1.0);
            }
        }
        lights
    }

    /// `text` in digits, colons and spaces; other letters are left out.
    #[must_use]
    pub fn number(text: &str) -> Self {
        let mut rows = vec![String::new(); 7];
        for letter in text.chars() {
            let picture: &[&str] = match letter {
                ':' => &[" ", " ", "#", " ", "#", " ", " "],
                ' ' => &[" "; 7],
                _ => match letter
                    .to_digit(10)
                    .and_then(|digit| usize::try_from(digit).ok())
                {
                    Some(digit) => &DIGITS[digit],
                    None => continue,
                },
            };
            for (row, part) in rows.iter_mut().zip(picture) {
                if !row.is_empty() {
                    row.push(' ');
                }
                row.push_str(part);
            }
        }
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        Self::from_rows(&rows)
    }

    /// Bars as high as `levels`, from 0 to 1, one for each column.
    #[must_use]
    pub fn levels(levels: &[f32], rows: u16) -> Self {
        let mut lights = Self::new(u16::try_from(levels.len()).unwrap_or(u16::MAX), rows);
        for (x, level) in (0..).zip(levels) {
            for y in 0..rows {
                let from_foot = f32::from(rows - y) / f32::from(rows);
                if *level >= from_foot {
                    lights.set(x, y, from_foot.mul_add(0.5, 0.5));
                }
            }
        }
        lights
    }

    /// Those outside of the board are left out.
    pub fn set(&mut self, x: u16, y: u16, light: f32) {
        if x < self.columns && y < self.rows {
            let index = usize::from(y) * usize::from(self.columns) + usize::from(x);
            self.light[index] = light.clamp(0.0, 1.0);
        }
    }

    #[must_use]
    pub fn get(&self, x: u16, y: u16) -> f32 {
        let index = usize::from(y) * usize::from(self.columns) + usize::from(x);
        let inside = x < self.columns;
        self.light
            .get(index)
            .copied()
            .filter(|_| inside)
            .unwrap_or(0.0)
    }
}

/// Animations of 7 by 7 lights.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pattern {
    /// Something goes round.
    Loader,
    /// Rings from the middle.
    Pulse,
    Wave,
    /// A tail winds its way to the middle.
    Snake,
}

impl Pattern {
    /// What it shows at `phase`, from 0 to 1.
    #[must_use]
    pub fn at(self, phase: f32) -> Lights {
        const SIDE: u16 = 7;
        let mut lights = Lights::new(SIDE, SIDE);
        let turn = phase * TAU;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let (left, top) = (f32::from(x) - 3.0, f32::from(y) - 3.0);
                let away = left.hypot(top);
                let light = match self {
                    Self::Loader => {
                        let behind = (turn - top.atan2(left)).rem_euclid(TAU) / TAU;
                        if (away - 2.6).abs() < 0.6 {
                            (1.0 - behind).max(0.15)
                        } else {
                            0.0
                        }
                    }
                    Self::Pulse => {
                        let ring = phase * 4.6;
                        let edge = 1.0 - (away - ring).abs();
                        let heart: f32 = if away < 0.5 { 1.0 } else { 0.0 };
                        heart.max(edge * (1.0 - phase))
                    }
                    Self::Wave => {
                        let middle = (left / 7.0).mul_add(TAU, turn).sin() * 2.5;
                        1.0 - (top - middle).abs()
                    }
                    Self::Snake => 0.0,
                };
                lights.set(x, y, light);
            }
        }
        if self == Self::Snake {
            let path = spiral(SIDE);
            let (head, _) = step(phase, path.len());
            let tail = [1.0, 0.8, 0.6, 0.4, 0.2];
            for (back, light) in tail.into_iter().enumerate() {
                if let Some((x, y)) = head.checked_sub(back).and_then(|place| path.get(place)) {
                    lights.set(*x, *y, light);
                }
            }
        }
        lights
    }

    const fn period(self) -> Duration {
        match self {
            Self::Loader => Duration::from_secs(1),
            Self::Pulse => Duration::from_millis(1_400),
            Self::Wave => Duration::from_secs(2),
            Self::Snake => Duration::from_secs(4),
        }
    }
}

/// From the corner around to the middle of a square board.
fn spiral(side: u16) -> Vec<(u16, u16)> {
    let mut path = Vec::new();
    for ring in 0..side.div_ceil(2) {
        let last = side - 1 - ring;
        path.extend((ring..=last).map(|x| (x, ring)));
        path.extend((ring + 1..=last).map(|y| (last, y)));
        path.extend((ring..last).rev().map(|x| (x, last)));
        path.extend((ring + 1..last).rev().map(|y| (ring, y)));
    }
    path
}

const DIGITS: [[&str; 7]; 10] = [
    [
        " ### ", "#   #", "#   #", "#   #", "#   #", "#   #", " ### ",
    ],
    [
        "  #  ", " ##  ", "  #  ", "  #  ", "  #  ", "  #  ", " ### ",
    ],
    [
        " ### ", "#   #", "    #", "   # ", "  #  ", " #   ", "#####",
    ],
    [
        " ### ", "#   #", "    #", "  ## ", "    #", "#   #", " ### ",
    ],
    [
        "   # ", "  ## ", " # # ", "#  # ", "#####", "   # ", "   # ",
    ],
    [
        "#####", "#    ", "#### ", "    #", "    #", "#   #", " ### ",
    ],
    [
        " ### ", "#    ", "#    ", "#### ", "#   #", "#   #", " ### ",
    ],
    [
        "#####", "    #", "   # ", "  #  ", " #   ", " #   ", " #   ",
    ],
    [
        " ### ", "#   #", "#   #", " ### ", "#   #", "#   #", " ### ",
    ],
    [
        " ### ", "#   #", "#   #", " ####", "    #", "    #", " ### ",
    ],
];

#[derive(Clone)]
enum Shown {
    Still(Rc<Lights>),
    Moving(Pattern),
}

/// `label` says what it shows.
#[derive(Clone)]
pub struct Matrix {
    label: String,
    shown: Shown,
    color: Option<Color>,
    dot: f32,
    gap: f32,
}

impl Matrix {
    #[must_use]
    pub fn new(label: impl Into<String>, lights: Lights) -> Self {
        Self::of(label.into(), Shown::Still(Rc::new(lights)))
    }

    #[must_use]
    pub fn moving(label: impl Into<String>, pattern: Pattern) -> Self {
        Self::of(label.into(), Shown::Moving(pattern))
    }

    const fn of(label: String, shown: Shown) -> Self {
        Self {
            label,
            shown,
            color: None,
            dot: 10.0,
            gap: 2.0,
        }
    }

    /// Defaults to that of text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How large a light is. Defaults to 10.
    #[must_use]
    pub const fn dot(mut self, dot: f32) -> Self {
        self.dot = dot;
        self
    }

    fn draw(&self, lights: Lights, on: Color, off: Color) -> Widget {
        let pitch = self.dot + self.gap;
        let size = Size::new(
            f32::from(lights.columns).mul_add(pitch, -self.gap),
            f32::from(lights.rows).mul_add(pitch, -self.gap),
        );
        let value = (lights, on, off, self.dot, pitch);
        drawing(size, value, |(lights, on, off, dot, pitch), canvas, _| {
            for y in 0..lights.rows {
                for x in 0..lights.columns {
                    let light = lights.get(x, y);
                    let (color, grown) = if light > 0.05 {
                        (fade(*on, light), if light > 0.5 { 0.5 } else { 0.45 })
                    } else {
                        (*off, 0.45)
                    };
                    let middle = Offset::new(
                        f32::from(x).mul_add(*pitch, dot / 2.0),
                        f32::from(y).mul_add(*pitch, dot / 2.0),
                    );
                    canvas.draw_circle(middle, dot * grown, &Paint::new().color(color));
                }
            }
        })
    }

    fn build(&self, theme: &Theme) -> Widget {
        let on = self.color.unwrap_or(theme.foreground);
        let off = fade(theme.muted_foreground, 0.15);
        let board = match &self.shown {
            Shown::Still(lights) => self.draw((**lights).clone(), on, off),
            Shown::Moving(pattern) => {
                let (own, pattern) = (self.clone(), *pattern);
                Looping::new(pattern.period(), move |phase| {
                    own.draw(pattern.at(phase), on, off)
                })
                .still(0.3)
                .into()
            }
        };
        Semantics::new(board)
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .container(true)
            .into()
    }
}

impl From<Matrix> for Widget {
    fn from(value: Matrix) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
