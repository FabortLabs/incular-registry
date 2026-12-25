# Spotlight

A soft light over a card that follows the pointer.

```sh
cargo incular add motionprimitives/spotlight
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{button::Button, card::Card, motionprimitives::spotlight::Spotlight};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Release notes")
        .description("Move the pointer over the card and the light follows.")
        .footer(Button::new("Read more"));
    SizedBox::new()
        .width(340.0)
        .child(Spotlight::new(card).radius(160.0))
        .into()
}
```

## ui/motionprimitives/spotlight.rs

```rust
//! A soft light over a card that follows the pointer.

use super::super::{
    drawing::{fade, over},
    motion::glide,
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, RadialGradient},
    prelude::*,
};
use std::time::Duration;

#[derive(Clone)]
pub struct Spotlight {
    child: Widget,
    radius: f32,
    color: Option<Color>,
    corners: Option<f32>,
}

impl Spotlight {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            radius: 120.0,
            color: None,
            corners: None,
        }
    }

    /// How far the light reaches.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The light in its middle. The default is a little of the text colour.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The corner radius of the child. The default is that of a card.
    #[must_use]
    pub fn corners(mut self, radius: f32) -> Self {
        self.corners = Some(radius);
        self
    }

    fn build(&self, at: &Signal<Offset>, lit: &Signal<bool>, theme: &Theme) -> Widget {
        let light = Light {
            at: at.get(),
            radius: self.radius,
            corners: self.corners.unwrap_or(theme.radius + 4.0),
            color: self.color.unwrap_or_else(|| fade(theme.foreground, 0.15)),
        };
        let child = self.child.clone();
        let target = if lit.get() { 1.0 } else { 0.0 };
        let shown = glide(0.0, target, Duration::from_millis(200), move |part| {
            let color = fade(light.color, 1.0).lerp_unclamped(fade(light.color, 0.0), 1.0 - part);
            over(child.clone(), Light { color, ..light }, draw)
        });
        let (enter, exit) = (lit.clone(), lit.clone());
        let (start, moved) = (at.clone(), at.clone());
        MouseRegion::new(shown)
            .on_enter(move |event| {
                start.set(event.local_position);
                enter.set(true);
            })
            .on_hover(move |event| {
                moved.set(event.local_position);
            })
            .on_exit(move |_| {
                exit.set(false);
            })
            .into()
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Light {
    at: Offset,
    radius: f32,
    corners: f32,
    color: Color,
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    let stops = GradientStops::new(vec![
        GradientStop {
            offset: 0.0,
            color: light.color,
        },
        GradientStop {
            offset: 1.0,
            color: fade(light.color, 0.0),
        },
    ]);
    let gradient = RadialGradient::new(light.at, light.radius, stops);
    let shape = RRect::uniform(
        Rect::from_origin_size(Offset::new(0.0, 0.0), size),
        light.corners,
    );
    canvas.draw_rrect(shape, &Paint::new().brush(gradient));
}

impl From<Spotlight> for Widget {
    fn from(value: Spotlight) -> Self {
        Self::with_mounted_value(
            || (Signal::new(Offset::new(0.0, 0.0)), Signal::new(false)),
            move |(at, lit), context| value.build(at, lit, &Theme::of(context)),
        )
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
