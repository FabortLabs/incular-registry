# Lightboard

A board of lamps on which words run past. Draw on it to light more.

```sh
cargo incular add cult/lightboard
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::cult::lightboard::Lightboard;
use incular::prelude::*;

pub fn preview() -> Widget {
    let board = Lightboard::new("Hello, Rust ♥");
    SizedBox::new().width(400.0).child(board).into()
}
```

## Examples

### Colour and speed

```rust
use crate::ui::{cult::lightboard::Lightboard, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    let board = Lightboard::new("Platform 9: 12 minutes late")
        .color(hex(0x4a_de_80))
        .speed(24.0);
    SizedBox::new().width(400.0).child(board).into()
}
```

## ui/cult/lightboard.rs

```rust
//! A board of lamps on which words run past. Draw on it to light more.

use super::super::{
    drawing::{fade, filling},
    letters::{position, spoken},
    motion::Looping,
    theme::hex,
};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::{collections::BTreeSet, rc::Rc, time::Duration};

/// The rows of a letter from the top, each a number of 5 bits.
const LETTERS: [(char, [u8; 7]); 47] = [
    ('A', [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11]),
    ('B', [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e]),
    ('C', [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e]),
    ('D', [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e]),
    ('E', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f]),
    ('F', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10]),
    ('G', [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f]),
    ('H', [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11]),
    ('I', [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c]),
    ('K', [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f]),
    ('M', [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11]),
    ('O', [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('P', [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10]),
    ('Q', [0x0e, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0d]),
    ('R', [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11]),
    ('S', [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e]),
    ('T', [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04]),
    ('W', [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0a]),
    ('X', [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11]),
    ('Y', [0x11, 0x11, 0x11, 0x0a, 0x04, 0x04, 0x04]),
    ('Z', [0x1f, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f]),
    ('0', [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e]),
    ('1', [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e]),
    ('2', [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f]),
    ('3', [0x1f, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0e]),
    ('4', [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02]),
    ('5', [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e]),
    ('6', [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e]),
    ('7', [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e]),
    ('9', [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c]),
    ('!', [0x04, 0x04, 0x04, 0x04, 0x00, 0x00, 0x04]),
    ('?', [0x0e, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x0c]),
    (',', [0x00, 0x00, 0x00, 0x00, 0x0c, 0x04, 0x08]),
    ('-', [0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x00]),
    ('+', [0x00, 0x04, 0x04, 0x1f, 0x04, 0x04, 0x00]),
    (':', [0x00, 0x0c, 0x0c, 0x00, 0x0c, 0x0c, 0x00]),
    ('/', [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x00]),
    ('\'', [0x0c, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00]),
    ('%', [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03]),
    ('♥', [0x00, 0x0a, 0x1f, 0x1f, 0x0e, 0x04, 0x00]),
];
/// The rows of lamps, of which the letters take 7.
const ROWS: u16 = 11;
/// From lamp to lamp.
const STEP: f32 = 8.0;

/// The columns of lamps that show `text`, each with a bit for each row. What
/// it has no letter for stays dark.
fn columns(text: &str) -> Vec<u8> {
    let mut columns = Vec::new();
    for letter in text.to_uppercase().chars() {
        let rows = LETTERS.iter().find(|(known, _)| *known == letter);
        let rows = rows.map_or([0; 7], |(_, rows)| *rows);
        for column in (0..5).rev() {
            let lamps = rows.iter().enumerate();
            let lit = lamps.map(|(row, lamps)| (lamps >> column & 1) << row);
            columns.push(lit.sum());
        }
        columns.push(0);
    }
    columns
}

/// As wide as its parent, which must bound it.
#[derive(Clone, Debug)]
pub struct Lightboard {
    text: String,
    color: Color,
    speed: f32,
}

type Drawn = Signal<BTreeSet<(u16, u16)>>;

impl Lightboard {
    /// It knows the letters from A to Z, digits and the common signs.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: hex(0xfb_bf_24),
            speed: 12.0,
        }
    }

    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// How many lamps the words pass in a second. Defaults to 12.
    #[must_use]
    pub fn speed(mut self, lamps: f32) -> Self {
        self.speed = lamps.max(0.1);
        self
    }

    fn build(&self, drawn: &Drawn) -> Widget {
        let words: Rc<[u8]> = columns(&self.text).into();
        // Some lamps stay dark between the end and the start.
        let around = position(words.len()) + 12.0;
        let period = Duration::from_secs_f32(around / self.speed);
        let color = self.color;
        let shown = drawn.clone();
        let board = Looping::new(period, move |phase| {
            let board = Board {
                words: words.clone(),
                // A lamp is on or off: the words go on lamp by lamp.
                passed: (phase * around).floor(),
                around,
                drawn: shown.get(),
                color,
            };
            filling(board, draw)
        });
        let light = |drawn: &Drawn, at: Offset| {
            let place = |along: f32| (0..u16::MAX).find(|lamp| f32::from(*lamp + 1) * STEP > along);
            if let (Some(column), Some(row)) = (place(at.x), place(at.y))
                && row < ROWS
            {
                drawn.update(|drawn| {
                    drawn.insert((column, row));
                });
            }
        };
        let (down, moved, clear) = (drawn.clone(), drawn.clone(), drawn.clone());
        let board = GestureDetector::new(board)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |details| light(&down, details.local_position))
            .on_pan_update(move |details| light(&moved, details.local_position))
            .on_double_tap(move || {
                clear.set(BTreeSet::new());
            });
        let board = SizedBox::new().height(f32::from(ROWS) * STEP).child(board);
        let board = Container::new()
            .padding(EdgeInsets::all(8.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x0c_0a_09))
                    .border(Border::new(1.0, hex(0x44_40_3c)))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(board);
        spoken(self.text.clone(), board)
    }
}

#[derive(PartialEq)]
struct Board {
    words: Rc<[u8]>,
    passed: f32,
    around: f32,
    drawn: BTreeSet<(u16, u16)>,
    color: Color,
}

impl Board {
    /// Whether the words light the lamp.
    fn says(&self, column: u16, row: u16) -> bool {
        let Some(row) = row.checked_sub((ROWS - 7) / 2).filter(|row| *row < 7) else {
            return false;
        };
        let place = (f32::from(column) + self.passed) % self.around;
        let lit = (0..self.words.len()).find(|index| position(*index) >= place);
        lit.and_then(|index| self.words.get(index))
            .is_some_and(|lit| lit >> row & 1 == 1)
    }
}

fn draw(board: &Board, canvas: &mut Canvas, size: Size) {
    let dark = Paint::new().color(fade(Color::WHITE, 0.09));
    let (lamp, glow) = (
        Paint::new().color(board.color),
        Paint::new().color(fade(board.color, 0.22)),
    );
    let columns = (0..u16::MAX).take_while(|column| f32::from(*column + 1) * STEP <= size.width);
    for column in columns {
        for row in 0..ROWS {
            let place = |lamp: u16| (f32::from(lamp) + 0.5) * STEP;
            let at = Offset::new(place(column), place(row));
            if board.says(column, row) || board.drawn.contains(&(column, row)) {
                canvas.draw_circle(at, STEP * 0.6, &glow);
                canvas.draw_circle(at, STEP * 0.36, &lamp);
            } else {
                canvas.draw_circle(at, STEP * 0.3, &dark);
            }
        }
    }
}

impl From<Lightboard> for Widget {
    fn from(value: Lightboard) -> Self {
        Self::with_mounted_value(
            || Signal::new(BTreeSet::new()),
            move |drawn, _| value.build(drawn),
        )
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
```
