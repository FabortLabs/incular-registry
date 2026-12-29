# Shimmer button

A dark button with a light that runs around its edge.

```sh
cargo incular add magicui/shimmer_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::magicui::shimmer_button::ShimmerButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    ShimmerButton::new("Get started").into()
}
```

## Examples

### Colours

```rust
use crate::ui::{magicui::shimmer_button::ShimmerButton, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    ShimmerButton::new("Go live")
        .colors(hex(0x1d_4e_d8), Color::WHITE)
        .into()
}
```

### Disabled

```rust
use crate::ui::magicui::shimmer_button::ShimmerButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    ShimmerButton::new("Not yet").enabled(false).into()
}
```

## ui/magicui/shimmer_button.rs

```rust
//! A dark button with a light that runs around its edge.

use super::super::{
    drawing::{behind, bounds, center, fade},
    motion::Looping,
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::{
    painting::{GradientStop, GradientStops, SweepGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

#[derive(Clone)]
pub struct ShimmerButton {
    label: String,
    enabled: bool,
    colors: Colors,
    period: Duration,
    on_press: Option<Rc<dyn Fn()>>,
}

#[derive(Clone, Copy)]
struct Colors {
    background: Color,
    text: Color,
    shimmer: Color,
}

impl ShimmerButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            colors: Colors {
                background: Color::BLACK,
                text: Color::WHITE,
                shimmer: Color::WHITE,
            },
            period: Duration::from_secs(3),
            on_press: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colours of the button and its label, which must contrast.
    #[must_use]
    pub fn colors(mut self, background: Color, text: Color) -> Self {
        self.colors.background = background;
        self.colors.text = text;
        self
    }

    /// The colour of the light.
    #[must_use]
    pub fn shimmer(mut self, color: Color) -> Self {
        self.colors.shimmer = color;
        self
    }

    /// How long the light takes to go around.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }
}

const HEIGHT: f32 = 44.0;

#[derive(PartialEq)]
struct Edge {
    phase: f32,
    background: Color,
    shimmer: Color,
}

fn draw(edge: &Edge, canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 1.5;
    /// The part of the turn that the light spreads over.
    const SPREAD: f32 = 0.25;
    let shape = |inset: f32| RRect::uniform(bounds(size, inset), HEIGHT / 2.0 - inset);
    let resting = fade(edge.shimmer, 0.15);
    let stop = |offset, color| GradientStop { offset, color };
    let mut light = SweepGradient::new(
        center(size),
        0.0,
        GradientStops::new(vec![
            stop(0.0, resting),
            stop(SPREAD, edge.shimmer),
            stop(SPREAD * 1.1, resting),
            stop(1.0, resting),
        ]),
    );
    light.rotation = edge.phase * TAU;
    canvas.draw_rrect(shape(0.0), &Paint::new().color(edge.background));
    canvas.draw_rrect(shape(0.0), &Paint::new().brush(light));
    canvas.draw_rrect(shape(WIDTH), &Paint::new().color(edge.background));
}

fn face(value: &ShimmerButton, state: Interaction) -> Widget {
    let Colors {
        background,
        text,
        shimmer,
    } = value.colors;
    let shade = match (state.pressed, state.hovered) {
        (true, _) => 25,
        (false, true) => 15,
        (false, false) => 0,
    };
    let background = mix(background, text, shade);
    let label: Widget = Container::new()
        .height(HEIGHT)
        .padding(EdgeInsets::symmetric(24.0, 0.0))
        .child(
            Row::new([Text::new(value.label.clone())
                .style(Theme::label(text))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        )
        .into();
    let lit = Looping::new(value.period, move |phase| {
        let edge = Edge {
            phase,
            background,
            shimmer,
        };
        behind(label.clone(), edge, draw)
    });
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, lit).into()
}

impl From<ShimmerButton> for Widget {
    fn from(value: ShimmerButton) -> Self {
        let drawn = value.clone();
        let mut pressable = Pressable::new(value.label, move |_, state| face(&drawn, state))
            .enabled(value.enabled)
            .radius(HEIGHT / 2.0);
        if let Some(on_press) = value.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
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
