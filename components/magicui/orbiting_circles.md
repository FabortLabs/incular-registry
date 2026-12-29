# Orbiting circles

Children that circle a centre, each upright.

```sh
cargo incular add magicui/orbiting_circles
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{badge::Badge, magicui::orbiting_circles::OrbitingCircles};
use incular::prelude::*;

pub fn preview() -> Widget {
    let orbit = |names: &[&str], radius: f32| {
        OrbitingCircles::new(names.iter().map(|name| Badge::new(*name)))
            .radius(radius)
            .child_size(64.0)
    };
    Stack::new([
        orbit(&["Text", "Layout", "Focus", "Input"], 150.0),
        orbit(&["Rust", "GPU"], 70.0).reverse(true),
    ])
    .alignment(Alignment::CENTER)
    .into()
}
```

## ui/magicui/orbiting_circles.rs

```rust
//! Children that circle a centre, each upright.

use super::super::{
    drawing::{center, drawing, stroke},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

/// Stack several with different radii to build a solar system.
#[derive(Clone)]
pub struct OrbitingCircles {
    children: Vec<Widget>,
    radius: f32,
    child_size: f32,
    period: Duration,
    reverse: bool,
    path: bool,
}

impl OrbitingCircles {
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            children: children.into_iter().map(Into::into).collect(),
            radius: 160.0,
            child_size: 30.0,
            period: Duration::from_secs(20),
            reverse: false,
            path: true,
        }
    }

    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The width and height each child gets.
    #[must_use]
    pub fn child_size(mut self, size: f32) -> Self {
        self.child_size = size;
        self
    }

    /// How long one orbit takes.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Whether the orbit itself is drawn.
    #[must_use]
    pub fn path(mut self, path: bool) -> Self {
        self.path = path;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let value = self.clone();
        let side = self.radius.mul_add(2.0, self.child_size);
        let line = theme.border;
        Looping::new(self.period, move |phase| {
            let turn = if value.reverse { -phase } else { phase };
            let mut layers = Vec::new();
            if value.path {
                layers.push(drawing(
                    Size::new(side, side),
                    (value.radius, line),
                    |(radius, line), canvas, size| {
                        canvas.draw_circle(center(size), *radius, &stroke(*line, 1.0));
                    },
                ));
            }
            let count = f32::from(u16::try_from(value.children.len()).unwrap_or(u16::MAX));
            let places = (0_u16..).map(|index| (f32::from(index) / count + turn) * TAU);
            layers.extend(value.children.iter().zip(places).map(|(child, angle)| {
                let (sin, cos) = angle.sin_cos();
                Positioned::new(Center::new(child.clone()))
                    .left(value.radius * (1.0 + cos))
                    .top(value.radius * (1.0 + sin))
                    .width(value.child_size)
                    .height(value.child_size)
                    .into()
            }));
            SizedBox::new()
                .width(side)
                .height(side)
                .child(Stack::new(layers))
                .into()
        })
        .into()
    }
}

impl From<OrbitingCircles> for Widget {
    fn from(value: OrbitingCircles) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
