# Orb

A glowing ball that stirs with an agent's voice.

```sh
cargo incular add elevenlabs/orb
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{elevenlabs::orb::Orb, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let level = Signal::new(0.4);
    let orb = Orb::new("The assistant is speaking", level.clone());
    // Your audio code sets the level; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.05);
        let time = time.get_untracked();
        level.set((time * 9.0).sin().mul_add((time * 2.3).sin() * 0.4, 0.45));
    };
    let ball = SizedBox::new().width(180.0).height(180.0).child(orb);
    every(Duration::from_millis(50), Signal::new(true), listen, ball)
}
```

## ui/elevenlabs/orb.rs

```rust
//! A glowing ball that stirs with an agent's voice.

use super::super::{
    drawing::{center, fade, filling},
    motion::Looping,
    theme::hex,
};
use incular::{
    painting::{GradientStop, GradientStops, RadialGradient},
    prelude::*,
};
use std::{f32::consts::TAU, time::Duration};

/// Fills its parent, which must bound it.
#[derive(Clone)]
pub struct Orb {
    label: String,
    colors: [Color; 2],
    level: Signal<f32>,
}

impl Orb {
    /// `level` is how loud the voice is, from 0 to 1. Update it from your
    /// audio code.
    #[must_use]
    pub fn new(label: impl Into<String>, level: Signal<f32>) -> Self {
        Self {
            label: label.into(),
            colors: [hex(0xca_dc_fc), hex(0x5b_7f_b9)],
            level,
        }
    }

    /// The light and the deep colour.
    #[must_use]
    pub fn colors(mut self, light: Color, deep: Color) -> Self {
        self.colors = [light, deep];
        self
    }

    fn build(&self) -> Widget {
        let level = self.level.get().clamp(0.0, 1.0);
        let colors = self.colors;
        let ball = Looping::new(Duration::from_secs(8), move |phase| {
            let ball = Ball {
                phase,
                level,
                colors,
            };
            filling(ball, draw)
        });
        Semantics::new(ball)
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .into()
    }
}

#[derive(PartialEq)]
struct Ball {
    phase: f32,
    level: f32,
    colors: [Color; 2],
}

fn draw(ball: &Ball, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let whole = size.width.min(size.height) / 2.0;
    let radius = whole * ball.level.mul_add(0.12, 0.88);
    let [light, deep] = ball.colors;
    let mut glow = |at: Offset, reach: f32, color: Color, opacity: f32| {
        let stops = GradientStops::new(vec![
            GradientStop {
                offset: 0.0,
                color: fade(color, opacity),
            },
            GradientStop {
                offset: 1.0,
                color: fade(color, 0.0),
            },
        ]);
        let paint = Paint::new().brush(RadialGradient::new(at, reach, stops));
        canvas.draw_circle(middle, radius, &paint);
    };
    glow(middle, radius * 100.0, deep, 1.0);
    // Patches of light and shade that circle at their own pace.
    let patches = [
        (1.0, 0.0, 0.45, light, 1.0),
        (-1.0, 0.35, 0.5, light, 0.9),
        (2.0, 0.6, 0.55, deep, 0.7),
        (-2.0, 0.8, 0.35, Color::WHITE, 0.6),
    ];
    for (laps, start, distance, color, opacity) in patches {
        let (sin, cos) = (ball.phase.mul_add(laps, start) * TAU).sin_cos();
        let distance = distance * radius * ball.level.mul_add(0.4, 1.0);
        let at = Offset::new(
            cos.mul_add(distance, middle.x),
            sin.mul_add(distance, middle.y),
        );
        glow(at, radius * 0.95, color, opacity);
    }
}

impl From<Orb> for Widget {
    fn from(value: Orb) -> Self {
        Builder::new(move |_| value.build()).into()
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
