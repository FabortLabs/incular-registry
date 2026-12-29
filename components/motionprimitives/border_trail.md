# Border trail

A soft light that runs along the edge of something.

```sh
cargo incular add motionprimitives/border_trail
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{motionprimitives::border_trail::BorderTrail, theme::{Theme, hex}};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    BorderTrail::new(card("Syncing 128 files")).into()
}

/// Color and size
pub fn color() -> Widget {
    BorderTrail::new(card("Charging"))
        .color(hex(0x16_a3_4a))
        .size(110.0)
        .width(3.0)
        .period(Duration::from_secs(3))
        .into()
}

fn card(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let text = Text::new(text).style(Theme::label(theme.foreground));
        Container::new()
            .width(240.0)
            .height(100.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(text)
            .into()
    })
    .into()
}
```

## Examples

### Color and size

```rust
use crate::ui::{motionprimitives::border_trail::BorderTrail, theme::{Theme, hex}};
use incular::prelude::*;
use std::time::Duration;

pub fn color() -> Widget {
    BorderTrail::new(card("Charging"))
        .color(hex(0x16_a3_4a))
        .size(110.0)
        .width(3.0)
        .period(Duration::from_secs(3))
        .into()
}

fn card(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let text = Text::new(text).style(Theme::label(theme.foreground));
        Container::new()
            .width(240.0)
            .height(100.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(text)
            .into()
    })
    .into()
}
```

## ui/motionprimitives/border_trail.rs

```rust
//! A soft light that runs along the edge of something.

use super::super::{
    drawing::{bounds, fade, over},
    motion::Looping,
    theme::Theme,
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};
use std::time::Duration;

/// Shows on the edge only, so the light is a trail with soft ends.
#[derive(Clone)]
pub struct BorderTrail {
    child: Widget,
    size: f32,
    width: f32,
    radius: Option<f32>,
    color: Option<Color>,
    period: Duration,
}

impl BorderTrail {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            size: 60.0,
            width: 1.5,
            radius: None,
            color: None,
            period: Duration::from_secs(5),
        }
    }

    /// How far the light reaches. Defaults to 60.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Of the edge that it lights.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Of the corners of the child. The default is that of a card.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Defaults to that of the text.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How long one trip around takes.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Trail {
    phase: f32,
    size: f32,
    width: f32,
    radius: f32,
    color: Color,
}

fn draw(trail: &Trail, canvas: &mut Canvas, size: Size) {
    let edge = RRect::uniform(bounds(size, trail.width / 2.0), trail.radius);
    let mut outline = Path::builder();
    outline.add_rrect(edge);
    let Some(outline) = outline.build().compute_metrics(true).next() else {
        return;
    };
    let along = trail.phase * outline.length();
    let Some(place) = outline.tangent_for_offset(along) else {
        return;
    };
    let light = [1.0, 0.6, 0.0].map(|light| fade(trail.color, light));
    let light = RadialGradient::new(place.position, trail.size, GradientStops::even(&light));
    let paint = Paint::new().brush(light).stroke().stroke_width(trail.width);
    canvas.draw_rrect(edge, &paint);
}

impl From<BorderTrail> for Widget {
    fn from(value: BorderTrail) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let color = value.color.unwrap_or(theme.foreground);
            let radius = value.radius.unwrap_or(theme.radius + 4.0);
            let (child, size, width) = (value.child.clone(), value.size, value.width);
            Looping::new(value.period, move |phase| {
                let trail = Trail {
                    phase,
                    size,
                    width,
                    radius,
                    color,
                };
                over(child.clone(), trail, draw)
            })
            .into()
        })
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
