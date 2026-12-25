# Hover button

A button whose dot grows to fill it when the pointer comes.

```sh
cargo incular add magicui/hover_button
```

- Works with incular 0.1.6
- Also adds: drawing, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::magicui::hover_button::HoverButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoverButton::new("Point at me").on_press(|| {}).into()
}
```

## Examples

### Disabled

```rust
use crate::ui::magicui::hover_button::HoverButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    HoverButton::new("Not now").enabled(false).into()
}
```

## ui/magicui/hover_button.rs

```rust
//! A button whose dot grows to fill it when the pointer comes.

use super::super::{
    drawing::filling,
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::FractionalTranslation};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct HoverButton {
    label: String,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl HoverButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            on_press: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }
}

const HEIGHT: f32 = 40.0;
/// Where the middle of the dot is.
const DOT: f32 = 22.0;

#[derive(PartialEq)]
struct Dot {
    grown: f32,
    color: Color,
}

fn draw(dot: &Dot, canvas: &mut Canvas, size: Size) {
    let radius = dot.grown.mul_add(size.width, 4.0);
    let middle = Offset::new(DOT, size.height / 2.0);
    canvas.draw_circle(middle, radius, &Paint::new().color(dot.color));
}

/// The button when `grown`, from 0 to 1, of the change is done.
fn face(label: &str, theme: &Theme, grown: f32) -> Widget {
    let text = |color: Color| {
        Text::new(label.to_owned())
            .style(Theme::label(color))
            .max_lines(Some(1))
    };
    let line = |children: Vec<Widget>| {
        Row::new(children)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
    };
    let room = || SizedBox::new().width(16.0).height(HEIGHT).into();
    let padding = EdgeInsets::symmetric(16.0, 0.0);
    let before = Opacity::new(
        1.0 - grown,
        FractionalTranslation::new(
            Offset::new(grown * 0.3, 0.0),
            line(vec![room(), text(theme.foreground).into()]),
        ),
    );
    let after = Opacity::new(
        grown,
        FractionalTranslation::new(
            Offset::new((grown - 1.0) * 0.3, 0.0),
            line(vec![
                text(theme.primary_foreground).into(),
                mark(Mark::ArrowRight, 16.0, theme.primary_foreground),
            ]),
        ),
    );
    let dot = Dot {
        grown,
        color: theme.primary,
    };
    let radius = BorderRadius::circular(HEIGHT / 2.0);
    let content = Stack::new([
        Positioned::fill(filling(dot, draw)).into(),
        Padding::new(padding, before).into(),
        Widget::from(Positioned::fill(Center::new(after))),
    ]);
    Container::new()
        .height(HEIGHT)
        .decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border_radius(radius),
        )
        .foreground_decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, theme.border))
                .border_radius(radius),
        )
        .child(ClipRRect::new(radius, content))
        .into()
}

impl From<HoverButton> for Widget {
    fn from(value: HoverButton) -> Self {
        let label = value.label.clone();
        let mut button = Pressable::new(value.label, move |theme, state| {
            let grown = if state.hovered || state.focus_visible {
                1.0
            } else {
                0.0
            };
            let (label, theme) = (label.clone(), *theme);
            let face = glide(grown, grown, Duration::from_millis(300), move |grown| {
                face(&label, &theme, grown)
            });
            Opacity::new(if state.enabled { 1.0 } else { 0.5 }, face).into()
        })
        .enabled(value.enabled)
        .radius(HEIGHT / 2.0);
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
