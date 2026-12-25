# Glare hover

A streak of light that crosses its child when the pointer comes over it.

```sh
cargo incular add magicui/glare_hover
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pointer, theme

## Usage

```rust
use crate::ui::{magicui::glare_hover::GlareHover, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Container::new()
        .width(300.0)
        .height(180.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(hex(0x18_18_1b))
                .border_radius(BorderRadius::circular(12.0)),
        )
        .child(Text::new("Point at me").style(TextStyle::new().color(Color::WHITE)));
    GlareHover::new(card).into()
}
```

## ui/magicui/glare_hover.rs

```rust
//! A streak of light that crosses its child when the pointer comes over it.

use super::super::{
    drawing::{fade, filling},
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

#[derive(Clone)]
pub struct GlareHover {
    child: Widget,
    color: Color,
    angle: f32,
    duration: Duration,
    radius: Option<f32>,
}

impl GlareHover {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            color: fade(Color::WHITE, 0.4),
            angle: 30.0,
            duration: Duration::from_millis(700),
            radius: None,
        }
    }

    /// The light at its brightest.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// How far the streak leans, in degrees.
    #[must_use]
    pub fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// How long it takes to cross.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// The corner radius of the child. The default is that of a card.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
}

#[derive(PartialEq)]
struct Glare {
    phase: f32,
    color: Color,
    angle: f32,
}

fn draw(glare: &Glare, canvas: &mut Canvas, size: Size) {
    if glare.phase <= 0.0 || glare.phase >= 1.0 {
        return;
    }
    let (sin, cos) = glare.angle.to_radians().sin_cos();
    // Across the streak: from one corner to the other, and out of sight.
    let whole = size.width.mul_add(cos, size.height * sin);
    let half = whole * 0.25;
    let at = glare.phase.mul_add(2.0f32.mul_add(half, whole), -half);
    let place = |along: f32| Offset::new(cos * along, sin * along);
    let clear = fade(glare.color, 0.0);
    let stops = GradientStops::even(&[clear, glare.color, clear]);
    let light = LinearGradient::new(place(at - half), place(at + half), stops);
    let all = Rect::from_origin_size(Offset::new(0.0, 0.0), size);
    canvas.draw_rect(all, &Paint::new().brush(light));
}

impl From<GlareHover> for Widget {
    fn from(value: GlareHover) -> Self {
        Builder::new(move |context| {
            let radius = value
                .radius
                .unwrap_or_else(|| Theme::of(context).radius + 4.0);
            let value = value.clone();
            following(move |at| {
                let target = if at.is_some() { 1.0 } else { 0.0 };
                let (color, angle) = (value.color, value.angle);
                let streak = glide(0.0, target, value.duration, move |phase| {
                    let glare = Glare {
                        phase,
                        color,
                        angle,
                    };
                    filling(glare, draw)
                });
                let streak = ClipRRect::new(BorderRadius::circular(radius), streak);
                Stack::new([
                    value.child.clone(),
                    Positioned::fill(IgnorePointer::new(streak)).into(),
                ])
                .into()
            })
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
