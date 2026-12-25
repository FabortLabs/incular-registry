# Particle button

A button that throws sparks when it is pressed.

```sh
cargo incular add kokonutui/particle_button
```

- Works with incular 0.1.6
- Also adds: button, drawing, letters, theme

## Usage

```rust
use crate::ui::{button::Button, kokonutui::particle_button::ParticleButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0_u16),
        |bursts, _| {
            let count = bursts.clone();
            let button = Button::new("Save changes").on_press(move || {
                count.update(|count| *count = count.wrapping_add(1));
            });
            ParticleButton::new(button, bursts.clone()).into()
        },
    )
}
```

## ui/kokonutui/particle_button.rs

```rust
//! A button that throws sparks when it is pressed.

use super::super::{
    button::Button,
    drawing::{center, fade, filling, scatter, square},
    letters::run,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

/// Count `bursts` up when what the button does went well.
#[derive(Clone)]
pub struct ParticleButton {
    button: Button,
    bursts: Signal<u16>,
    color: Option<Color>,
}

impl ParticleButton {
    #[must_use]
    pub const fn new(button: Button, bursts: Signal<u16>) -> Self {
        Self {
            button,
            bursts,
            color: None,
        }
    }

    /// Defaults to the primary colour of the theme.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(PartialEq)]
struct Sparks {
    /// From 0 to 1.
    time: f32,
    burst: u16,
    color: Color,
}

fn draw(sparks: &Sparks, canvas: &mut Canvas, size: Size) {
    if sparks.time <= 0.0 || sparks.time >= 1.0 {
        return;
    }
    let middle = center(size);
    // Fast at first.
    let out = 1.0 - (1.0 - sparks.time).powi(3);
    let fall = sparks.time * sparks.time * 26.0;
    for spark in 0..36_u16 {
        let seed = sparks.burst.wrapping_mul(41).wrapping_add(spark);
        let random = |salt: u16| scatter(seed.wrapping_mul(7) ^ salt);
        let angle = (f32::from(spark) + random(0x31)) / 36.0 * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        let far = random(0x55).mul_add(46.0, 14.0) * out;
        // From the edge of the button.
        let at = Offset::new(
            cos.mul_add(middle.x + far, middle.x),
            sin.mul_add(middle.y + far, middle.y) + fall,
        );
        let radius = random(0x17).mul_add(2.2, 1.2) * (1.0 - sparks.time);
        let paint = Paint::new().color(fade(sparks.color, 1.0 - sparks.time));
        canvas.draw_oval(square(at, radius), &paint);
    }
}

impl From<ParticleButton> for Widget {
    fn from(value: ParticleButton) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).primary);
            let count = value.bursts.get();
            let sparks = run(f32::from(count), Duration::from_millis(900), move |phase| {
                let time = phase - f32::from(count) + 1.0;
                let burst = count;
                filling(Sparks { time, burst, color }, draw)
            });
            let layers = [
                Self::from(Positioned::fill(IgnorePointer::new(sparks))),
                value.button.clone().into(),
            ];
            Stack::new(layers).clip_behavior(Clip::None).into()
        })
        .into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
