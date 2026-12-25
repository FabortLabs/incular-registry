# Live button

A button with a dot that says something is live.

```sh
cargo incular add eldoraui/live_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::eldoraui::live_button::LiveButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    LiveButton::new("Watch the talk", || {}).into()
}
```

## ui/eldoraui/live_button.rs

```rust
//! A button with a dot that says something is live.

use super::super::{
    drawing::{center, drawing, fade, square},
    motion::Looping,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct LiveButton {
    label: String,
    color: Color,
    on_press: Rc<dyn Fn()>,
}

impl LiveButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            color: hex(0x06_b6_d4),
            on_press: Rc::new(on_press),
        }
    }

    /// The colour of the dot.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl From<LiveButton> for Widget {
    fn from(value: LiveButton) -> Self {
        let (label, color) = (value.label.clone(), value.color);
        Pressable::new(value.label, move |theme, state| {
            let edge = if state.hovered { color } else { theme.input };
            let dot = Looping::new(Duration::from_secs(2), move |phase| {
                drawing(Size::new(20.0, 20.0), (phase, color), draw)
            });
            let line = Row::new([
                Self::from(
                    Text::new(label.clone())
                        .style(Theme::label(theme.foreground))
                        .max_lines(Some(1)),
                ),
                dot.into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
            let fill = if state.pressed {
                theme.accent
            } else {
                theme.background
            };
            Container::new()
                .height(44.0)
                .padding(EdgeInsets::only(20.0, 0.0, 14.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, edge))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .on_press(move || (value.on_press)())
        .into()
    }
}

/// A dot, and a ring that leaves it.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "every drawing takes this"
)]
fn draw(&(phase, color): &(f32, Color), canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    let ring = Paint::new().color(fade(color, (1.0 - phase) * 0.5));
    canvas.draw_oval(square(middle, phase.mul_add(5.0, 5.0)), &ring);
    canvas.draw_oval(square(middle, 5.0), &Paint::new().color(color));
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
