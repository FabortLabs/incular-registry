# Glow effect

Light in several colours that moves behind something.

```sh
cargo incular add motionprimitives/glow_effect
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{button::Button, motionprimitives::glow_effect::{Glow, GlowEffect}};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    example("Turning", Glow::Turn)
}

fn example(label: &str, glow: Glow) -> Widget {
    GlowEffect::new(Button::new(label))
        .glow(glow)
        .period(Duration::from_secs(3))
        .into()
}
```

## Examples

### Pulse

```rust
use crate::ui::{button::Button, motionprimitives::glow_effect::{Glow, GlowEffect}};
use incular::prelude::*;
use std::time::Duration;

pub fn pulse() -> Widget {
    example("Pulsing", Glow::Pulse)
}

fn example(label: &str, glow: Glow) -> Widget {
    GlowEffect::new(Button::new(label))
        .glow(glow)
        .period(Duration::from_secs(3))
        .into()
}
```

### Breathe

```rust
use crate::ui::{button::Button, motionprimitives::glow_effect::{Glow, GlowEffect}};
use incular::prelude::*;
use std::time::Duration;

pub fn breathe() -> Widget {
    example("Breathing", Glow::Breathe)
}

fn example(label: &str, glow: Glow) -> Widget {
    GlowEffect::new(Button::new(label))
        .glow(glow)
        .period(Duration::from_secs(3))
        .into()
}
```

### Colours

```rust
use crate::ui::{button::Button, motionprimitives::glow_effect::GlowEffect, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    GlowEffect::new(Button::new("Two blues"))
        .colors([hex(0x0009_4cff), hex(0x0022_d3ee)])
        .blur(8.0)
        .into()
}
```

## ui/motionprimitives/glow_effect.rs

```rust
//! Light in several colours that moves behind something.

use super::super::{
    drawing::{center, fade, filling},
    motion::Looping,
    theme::hex,
};
use incular::{
    config::Clip,
    painting::{GradientStop, GradientStops, RadialGradient},
    prelude::*,
    widgets::{IgnorePointer, ImageFiltered},
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// How the light moves.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Glow {
    /// The colours go around.
    #[default]
    Turn,
    /// It gets stronger and weaker.
    Pulse,
    /// It gets larger and smaller.
    Breathe,
}

#[derive(Clone)]
pub struct GlowEffect {
    child: Widget,
    colors: Rc<[Color]>,
    glow: Glow,
    blur: f32,
    period: Duration,
}

impl GlowEffect {
    /// The child should cover its box, or the light shows through it.
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            colors: Rc::new([
                hex(0x00ff_5733),
                hex(0x0033_ff57),
                hex(0x0033_57ff),
                hex(0x00f1_c40f),
            ]),
            glow: Glow::default(),
            blur: 12.0,
            period: Duration::from_secs(5),
        }
    }

    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    #[must_use]
    pub fn glow(mut self, glow: Glow) -> Self {
        self.glow = glow;
        self
    }

    /// How soft the light is. Defaults to 12.
    #[must_use]
    pub fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// How long one round takes. Defaults to 5 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Light {
    colors: Rc<[Color]>,
    turn: f32,
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let shape = Rect::from_origin_size(Offset::ZERO, size);
    canvas.save();
    canvas.clip_rrect(RRect::uniform(shape, 16.0), true);
    let count = f32::from(u16::try_from(light.colors.len()).unwrap_or(u16::MAX));
    for (index, color) in (0_u16..).zip(light.colors.iter()) {
        let angle = (f32::from(index) / count + light.turn) * TAU;
        let at = Offset::new(
            angle.cos().mul_add(size.width / 2.2, middle.x),
            angle.sin().mul_add(size.height / 2.2, middle.y),
        );
        let stops = [(0.0, 1.0), (0.5, 0.8), (1.0, 0.0)];
        let stops = stops.map(|(offset, light)| GradientStop {
            offset,
            color: fade(*color, light),
        });
        let reach = size.width.max(size.height) * 0.7;
        let brush = RadialGradient::new(at, reach, GradientStops::new(stops.to_vec()));
        canvas.draw_rect(shape, &Paint::new().brush(brush));
    }
    canvas.restore();
}

impl From<GlowEffect> for Widget {
    fn from(value: GlowEffect) -> Self {
        let (colors, glow, blur) = (value.colors, value.glow, value.blur);
        let light = Looping::new(value.period, move |phase| {
            // There and back again.
            let wave = (phase * TAU).cos().mul_add(-0.5, 0.5);
            let turn = if glow == Glow::Turn { phase } else { 0.0 };
            let colors = colors.clone();
            let light = ImageFiltered::blur(blur, filling(Light { colors, turn }, draw));
            match glow {
                Glow::Turn => light.into(),
                Glow::Pulse => Opacity::new(0.6_f32.mul_add(wave, 0.4), light).into(),
                Glow::Breathe => Transform::scale(0.08_f32.mul_add(wave, 0.98), light).into(),
            }
        });
        let light = IgnorePointer::new(light);
        Stack::new([
            Self::from(
                Positioned::new(light)
                    .left(-4.0)
                    .top(-4.0)
                    .right(-4.0)
                    .bottom(-4.0),
            ),
            value.child,
        ])
        .clip_behavior(Clip::None)
        .into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
