# Particles

Specks that drift, and lean towards the pointer.

```sh
cargo incular add magicui/particles
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::magicui::particles::Particles;
use incular::prelude::*;

pub fn preview() -> Widget {
    Particles::new().count(140).into()
}
```

## Examples

### Large and few

```rust
use crate::ui::{magicui::particles::Particles, theme::hex};
use incular::prelude::*;

pub fn large() -> Widget {
    Particles::new()
        .count(30)
        .size(4.0)
        .color(hex(0xf5_9e_0b))
        .into()
}
```

## ui/magicui/particles.rs

```rust
//! Specks that drift, and lean towards the pointer.

use super::super::{
    drawing::{fade, filling, scatter},
    motion::{Looping, glide},
    pointer::following,
    theme::Theme,
};
use incular::{prelude::*, widgets::LayoutBuilder};
use std::{f32::consts::PI, time::Duration};

/// Fills its parent, which must bound it. Put content over it in a `Stack`.
#[derive(Clone, Copy, Debug)]
pub struct Particles {
    count: u16,
    size: f32,
    color: Option<Color>,
    pull: f32,
}

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}

impl Particles {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 100,
            size: 1.0,
            color: None,
            pull: 24.0,
        }
    }

    #[must_use]
    pub const fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    /// The radius of the smallest speck. The largest is three times that.
    #[must_use]
    pub const fn size(mut self, radius: f32) -> Self {
        self.size = radius;
        self
    }

    /// The default is the colour of text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How far the closest specks move with the pointer. 0 keeps them where
    /// they are.
    #[must_use]
    pub const fn pull(mut self, distance: f32) -> Self {
        self.pull = distance;
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Specks {
    phase: f32,
    /// Where the pointer pulls, from -1 to 1 each way.
    towards: Offset,
    count: u16,
    size: f32,
    pull: f32,
    color: Color,
}

fn draw(specks: &Specks, canvas: &mut Canvas, size: Size) {
    for index in 0..specks.count {
        // How often it crosses in one round, whole so the loop has no seam.
        let drift = |seed: u16| scatter(index ^ seed).mul_add(5.0, -2.0).floor();
        let along = |start: u16, seed: u16| {
            specks
                .phase
                .mul_add(drift(seed), scatter(index ^ start))
                .rem_euclid(1.0)
        };
        let (x, y) = (along(0x1111, 0x2222), along(0x3333, 0x4444));
        // Nothing pops up at an edge.
        let light = (x * PI).sin() * (y * PI).sin();
        let near = scatter(index ^ 0x0f0f);
        let at = Offset::new(
            x.mul_add(size.width, specks.towards.x * specks.pull * near),
            y.mul_add(size.height, specks.towards.y * specks.pull * near),
        );
        let paint = Paint::new().color(fade(specks.color, light * near.mul_add(0.6, 0.2)));
        canvas.draw_circle(at, specks.size * near.mul_add(2.0, 1.0), &paint);
    }
}

fn build(value: Particles, color: Color) -> Widget {
    LayoutBuilder::new(move |_, constraints| {
        let size = constraints.biggest();
        following(move |at| {
            let part = |at: f32, all: f32| (at / all.max(1.0)).mul_add(2.0, -1.0);
            let towards = at.map_or_else(
                || Offset::new(0.0, 0.0),
                |at| Offset::new(part(at.x, size.width), part(at.y, size.height)),
            );
            let start = Offset::new(0.0, 0.0);
            glide(start, towards, Duration::from_millis(600), move |towards| {
                Looping::new(Duration::from_secs(60), move |phase| {
                    let specks = Specks {
                        phase,
                        towards,
                        count: value.count,
                        size: value.size,
                        pull: value.pull,
                        color,
                    };
                    ClipRect::new(filling(specks, draw)).into()
                })
                .into()
            })
        })
    })
    .into()
}

impl From<Particles> for Widget {
    fn from(value: Particles) -> Self {
        Builder::new(move |context| {
            let color = value.color.unwrap_or_else(|| Theme::of(context).foreground);
            build(value, color)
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
