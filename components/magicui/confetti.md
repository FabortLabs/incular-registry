# Confetti

Paper that rains down when there is something to celebrate.

```sh
cargo incular add magicui/confetti
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::{button::Button, magicui::confetti::Confetti};
use incular::prelude::*;

pub fn preview() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Celebrate").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, button).into()
}
```

## Examples

### From the corners

```rust
use crate::ui::{button::Button, magicui::confetti::{Confetti, ConfettiSource}};
use incular::prelude::*;

pub fn corners() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Both sides").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, SizedBox::expand().child(Center::new(button)))
        .source(ConfettiSource::Corners)
        .into()
}
```

### Rain

```rust
use crate::ui::{button::Button, magicui::confetti::{Confetti, ConfettiSource}};
use incular::prelude::*;

pub fn rain() -> Widget {
    let bursts = Signal::new(0);
    let more = bursts.clone();
    let button = Button::new("Let it rain").on_press(move || more.update(|bursts| *bursts += 1));
    Confetti::new(bursts, SizedBox::expand().child(Center::new(button)))
        .source(ConfettiSource::Rain)
        .count(160)
        .into()
}
```

## ui/magicui/confetti.rs

```rust
//! Paper that rains down when there is something to celebrate.

use super::super::{
    drawing::{fade, filling, scatter},
    letters::run,
    theme::hex,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::{f32::consts::TAU, rc::Rc, sync::Arc, time::Duration};

/// Where the paper comes from.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ConfettiSource {
    /// Up from the middle of the child.
    #[default]
    Middle,
    /// From both lower corners.
    Corners,
    /// Down from the whole upper edge.
    Rain,
}

/// The paper is drawn over the child and around it, so it needs no room of
/// its own.
#[derive(Clone)]
pub struct Confetti {
    child: Widget,
    bursts: Signal<u32>,
    count: u16,
    source: ConfettiSource,
    power: f32,
    colors: Rc<[Color]>,
}

impl Confetti {
    /// Whenever `bursts` changes, there is a new one. It starts at 0.
    #[must_use]
    pub fn new(bursts: Signal<u32>, child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            bursts,
            count: 90,
            source: ConfettiSource::default(),
            power: 520.0,
            colors: Rc::new([
                hex(0x26_cc_ff),
                hex(0xa2_5a_fd),
                hex(0xff_5e_7e),
                hex(0x88_ff_5a),
                hex(0xfc_ff_42),
                hex(0xff_a6_2d),
            ]),
        }
    }

    /// How many pieces of paper there are in a burst.
    #[must_use]
    pub fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    #[must_use]
    pub fn source(mut self, source: ConfettiSource) -> Self {
        self.source = source;
        self
    }

    /// How fast the paper starts, in pixels a second.
    #[must_use]
    pub fn power(mut self, speed: f32) -> Self {
        self.power = speed;
        self
    }

    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }
}

/// How long the paper falls.
const SECONDS: f32 = 3.0;

#[derive(PartialEq)]
struct Paper {
    phase: f32,
    burst: u32,
    count: u16,
    source: ConfettiSource,
    power: f32,
    colors: Rc<[Color]>,
}

fn draw(paper: &Paper, canvas: &mut Canvas, size: Size) {
    /// How strongly the air holds the paper back, for each second.
    const AIR: f32 = 2.4;
    const GRAVITY: f32 = 420.0;
    if paper.phase >= 1.0 {
        return;
    }
    let time = paper.phase * SECONDS;
    // The way under a drag that grows with speed.
    let slowed = (1.0 - (-AIR * time).exp()) / AIR;
    let burst = u16::try_from(paper.burst % 97).unwrap_or_default();
    for (index, color) in (0..paper.count).zip(paper.colors.iter().cycle()) {
        let part = |seed: u16| scatter(index ^ seed ^ burst.wrapping_mul(613));
        // Degrees from upright, to the right.
        let spread = part(0x11).mul_add(2.0, -1.0);
        let (start, angle, speed) = match paper.source {
            ConfettiSource::Middle => (
                Offset::new(size.width / 2.0, size.height / 2.0),
                spread * 45.0,
                1.0,
            ),
            ConfettiSource::Corners => {
                let side = f32::from(index % 2);
                let inwards = side.mul_add(-2.0, 1.0);
                let start = Offset::new(side * size.width, size.height);
                (start, inwards.mul_add(35.0, spread * 18.0), 1.3)
            }
            ConfettiSource::Rain => (
                Offset::new(part(0x99) * size.width, 0.0),
                spread * 90.0,
                0.2,
            ),
        };
        let speed = part(0x22).mul_add(0.7, 0.3) * paper.power * speed;
        let (sin, cos) = angle.to_radians().sin_cos();
        let sway = part(0x33).mul_add(TAU, time * 5.0).sin() * 6.0;
        let at = Offset::new(
            (sin * speed).mul_add(slowed, start.x) + sway,
            // The fall gets steady, as that of paper does.
            (-cos * speed).mul_add(slowed, GRAVITY.mul_add((time - slowed) / AIR, start.y)),
        );
        let turn = part(0x44).mul_add(TAU, time * part(0x55).mul_add(9.0, 3.0));
        let light = ((1.0 - paper.phase) * 2.5).min(1.0);
        let paint = Paint::new().color(fade(*color, light));
        let half = part(0x66).mul_add(2.0, 3.0);
        if index % 3 == 0 {
            canvas.draw_circle(at, half * 0.8, &paint);
            continue;
        }
        // A piece that tumbles shows its flat side and its edge by turns.
        let flat = (turn * 1.7).sin().abs().max(0.15);
        let (sin, cos) = turn.sin_cos();
        let corner = |across: f32, down: f32| {
            let (x, y) = (across * half, down * half * 1.4 * flat);
            Offset::new(
                cos.mul_add(x, sin.mul_add(-y, at.x)),
                sin.mul_add(x, cos.mul_add(y, at.y)),
            )
        };
        let mut piece = Path::builder();
        piece.move_to(corner(-1.0, -1.0));
        piece.line_to(corner(1.0, -1.0));
        piece.line_to(corner(1.0, 1.0));
        piece.line_to(corner(-1.0, 1.0));
        piece.close();
        canvas.draw_path(Arc::new(piece.build()), &paint, FillRule::NonZero);
    }
}

impl From<Confetti> for Widget {
    fn from(value: Confetti) -> Self {
        Builder::new(move |context| {
            let burst = value.bursts.get();
            let shown = burst > 0 && !context.disable_animations();
            let paper = shown.then(|| {
                let value = value.clone();
                let falling = run(1.0, Duration::from_secs_f32(SECONDS), move |phase| {
                    let paper = Paper {
                        phase,
                        burst,
                        count: value.count,
                        source: value.source,
                        power: value.power,
                        colors: value.colors.clone(),
                    };
                    filling(paper, draw)
                });
                let falling = KeyedSubtree::new(ValueKey::new(burst), falling);
                Positioned::fill(IgnorePointer::new(falling)).into()
            });
            Stack::new(std::iter::once(value.child.clone()).chain(paper))
                .clip_behavior(Clip::None)
                .into()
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
