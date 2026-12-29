# Pulsating button

A button that sends out waves to ask for attention.

```sh
cargo incular add magicui/pulsating_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::magicui::pulsating_button::PulsatingButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    PulsatingButton::new("Join the beta").distance(12.0).into()
}
```

## ui/magicui/pulsating_button.rs

```rust
//! A button that sends out waves to ask for attention.

use super::super::{
    drawing::fade,
    motion::Looping,
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct PulsatingButton {
    label: String,
    color: Option<Color>,
    distance: f32,
    period: Duration,
    on_press: Option<Rc<dyn Fn()>>,
}

impl PulsatingButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            color: None,
            distance: 8.0,
            period: Duration::from_millis(1500),
            on_press: None,
        }
    }

    /// The colour of the waves. The default is that of the button.
    #[must_use]
    pub fn pulse_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How far the waves reach.
    #[must_use]
    pub fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// How long one wave takes.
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

    fn face(&self, theme: &Theme, state: Interaction) -> Widget {
        let shade = if state.hovered || state.pressed {
            10
        } else {
            0
        };
        let fill = mix(theme.primary, theme.background, shade);
        let wave = self.color.unwrap_or(fill);
        let (distance, radius) = (self.distance, theme.radius);
        let label: Widget = Row::new([Text::new(self.label.clone())
            .style(Theme::label(theme.primary_foreground))
            .max_lines(Some(1))])
        .main_axis_size(MainAxisSize::Min)
        .into();
        Looping::new(self.period, move |phase| {
            let shadow = BoxShadow::new(
                fade(wave, (1.0 - phase) * 0.5),
                Offset::ZERO,
                0.0,
                distance * phase,
            );
            Container::new()
                .height(40.0)
                .padding(EdgeInsets::symmetric(16.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(radius))
                        .box_shadow([shadow]),
                )
                .child(label.clone())
                .into()
        })
        .into()
    }
}

impl From<PulsatingButton> for Widget {
    fn from(value: PulsatingButton) -> Self {
        let drawn = value.clone();
        let mut pressable =
            Pressable::new(value.label, move |theme, state| drawn.face(theme, state));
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
