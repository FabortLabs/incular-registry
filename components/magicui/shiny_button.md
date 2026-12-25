# Shiny button

A quiet button with a light that crosses it now and then.

```sh
cargo incular add magicui/shiny_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::magicui::shiny_button::ShinyButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    ShinyButton::new("Shiny").on_press(|| {}).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::magicui::shiny_button::ShinyButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    ShinyButton::new("Dull").enabled(false).into()
}
```

## ui/magicui/shiny_button.rs

```rust
//! A quiet button with a light that crosses it now and then.

use super::super::{
    drawing::{bounds, fade, over},
    motion::Looping,
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct ShinyButton {
    label: String,
    enabled: bool,
    period: Duration,
    on_press: Option<Rc<dyn Fn()>>,
}

impl ShinyButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            period: Duration::from_millis(2500),
            on_press: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The time from one light to the next.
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

#[derive(PartialEq)]
struct Shine {
    phase: f32,
    light: Color,
    radius: f32,
}

fn draw(shine: &Shine, canvas: &mut Canvas, size: Size) {
    /// The part of the time in which nothing moves.
    const REST: f32 = 0.4;
    let way = (shine.phase / (1.0 - REST)).min(1.0);
    let at = way.mul_add(size.width * 2.0, -size.width / 2.0);
    let reach = size.width * 0.3;
    let light = |strong: f32| {
        let clear = fade(shine.light, 0.0);
        LinearGradient::new(
            Offset::new(at - reach, 0.0),
            Offset::new(at + reach, size.height),
            GradientStops::even(&[clear, fade(shine.light, strong), clear]),
        )
    };
    let shape = |inset: f32| RRect::uniform(bounds(size, inset), shine.radius - inset);
    canvas.draw_rrect(shape(0.0), &Paint::new().brush(light(0.12)));
    let edge = Paint::new().brush(light(0.7)).stroke().stroke_width(1.0);
    canvas.draw_rrect(shape(0.5), &edge);
}

fn face(value: &ShinyButton, theme: &Theme, state: Interaction) -> Widget {
    let shade = match (state.pressed, state.hovered) {
        (true, _) => 14,
        (false, true) => 7,
        (false, false) => 0,
    };
    let (light, radius) = (theme.foreground, theme.radius);
    let label: Widget = Container::new()
        .height(40.0)
        .padding(EdgeInsets::symmetric(24.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(mix(theme.background, theme.foreground, shade))
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(radius)),
        )
        .child(
            Row::new([Text::new(value.label.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        )
        .into();
    let lit = Looping::new(value.period, move |phase| {
        let shine = Shine {
            phase,
            light,
            radius,
        };
        over(label.clone(), shine, draw)
    });
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, lit).into()
}

impl From<ShinyButton> for Widget {
    fn from(value: ShinyButton) -> Self {
        let drawn = value.clone();
        let mut button =
            Pressable::new(value.label, move |theme, state| face(&drawn, theme, state))
                .enabled(value.enabled);
        if let Some(on_press) = value.on_press {
            button = button.on_press(move || on_press());
        }
        button.into()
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
