# Photon beam

Signals that run along lines which come together in a bundle.

```sh
cargo incular add eldoraui/photon_beam
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::eldoraui::photon_beam::PhotonBeam;
use incular::prelude::*;

pub fn preview() -> Widget {
    PhotonBeam::new().into()
}
```

## Examples

### Colours

```rust
use crate::ui::{eldoraui::photon_beam::PhotonBeam, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    PhotonBeam::new()
        .colors(hex(0x001a_0b1f), hex(0x007e_22ce), hex(0x00f4_72b6))
        .count(24)
        .into()
}
```

## ui/eldoraui/photon_beam.rs

```rust
//! Signals that run along lines which come together in a bundle.

use super::super::{
    drawing::{fade, filling, scatter, stroke},
    motion::Looping,
    theme::hex,
};
use incular::prelude::*;
use std::{f32::consts::TAU, sync::Arc, time::Duration};

/// It fills its parent, which must have a size. Put it behind something in a
/// [`Stack`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhotonBeam {
    background: Color,
    line: Color,
    signal: Color,
    count: u16,
}

impl PhotonBeam {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            background: hex(0x0008_0808),
            line: hex(0x0000_5f6f),
            signal: hex(0x0000_d9ff),
            count: 40,
        }
    }

    #[must_use]
    pub const fn colors(mut self, background: Color, line: Color, signal: Color) -> Self {
        self.background = background;
        self.line = line;
        self.signal = signal;
        self
    }

    /// How many lines there are. Defaults to 40.
    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }
}

impl Default for PhotonBeam {
    fn default() -> Self {
        Self::new()
    }
}

/// Where line `lane`, from -1 to 1, is once `x`, from 0 to 1, of the width is
/// over.
fn height(lane: f32, x: f32, phase: f32, size: Size) -> f32 {
    /// Where the lines are together.
    const BUNDLED: f32 = 0.55;
    let open = (1.0 - x / BUNDLED).max(0.0);
    // Flat at both ends.
    let open = open * open * 2.0_f32.mul_add(-open, 3.0);
    let wave = lane.mul_add(3.0, x.mul_add(2.0, phase) * TAU).sin() * 0.012;
    let spread = open.mul_add(0.46, 0.05);
    lane.mul_add(spread, 0.5 + wave) * size.height
}

fn draw(&(beam, phase): &(PhotonBeam, f32), canvas: &mut Canvas, size: Size) {
    const STEPS: u8 = 48;
    /// How many pieces a signal and its tail have.
    const TAIL: u8 = 10;
    let screen = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(screen, &Paint::new().color(beam.background));
    let last = f32::from(beam.count.max(2) - 1);
    for number in 0..beam.count {
        let lane = (f32::from(number) / last).mul_add(2.0, -1.0);
        let at = |x: f32| Offset::new(x * size.width, height(lane, x, phase, size));
        let mut path = Path::builder();
        path.move_to(at(0.0));
        for step in 1..=STEPS {
            path.line_to(at(f32::from(step) / f32::from(STEPS)));
        }
        let path = Arc::new(path.build());
        canvas.draw_path(path, &stroke(fade(beam.line, 0.55), 1.0), FillRule::NonZero);
        // Whole rounds in a period, so that nothing jumps.
        let rounds = scatter(number ^ 0x31).mul_add(3.0, 2.0).floor();
        let head = phase.mul_add(rounds, scatter(number ^ 0x77)).fract() * 1.2;
        for piece in 0..TAIL {
            let share = f32::from(piece) / f32::from(TAIL);
            let from = share.mul_add(0.12, head - 0.12);
            let to = from + 0.012;
            if from >= 0.0 && to <= 1.0 {
                let glow = stroke(fade(beam.signal, share * 0.25), 6.0);
                canvas.draw_line(at(from), at(to), &glow);
                canvas.draw_line(at(from), at(to), &stroke(fade(beam.signal, share), 1.6));
            }
        }
    }
}

impl From<PhotonBeam> for Widget {
    fn from(value: PhotonBeam) -> Self {
        let beam = ClipRect::new(Looping::new(Duration::from_secs(14), move |phase| {
            filling((value, phase), draw)
        }));
        IgnorePointer::new(beam).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
