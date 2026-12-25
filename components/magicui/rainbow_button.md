# Rainbow button

A button in a rainbow that glows below it.

```sh
cargo incular add magicui/rainbow_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::magicui::rainbow_button::RainbowButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    RainbowButton::new("Get unlimited access")
        .on_press(|| {})
        .into()
}
```

## Examples

### Disabled

```rust
use crate::ui::magicui::rainbow_button::RainbowButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    RainbowButton::new("Sold out").enabled(false).into()
}
```

## ui/magicui/rainbow_button.rs

```rust
//! A button in a rainbow that glows below it.

use super::super::{
    drawing::{bounds, filling},
    motion::Looping,
    pressable::{Interaction, Pressable},
    theme::{Theme, hex, mix},
};
use incular::{
    config::Clip,
    painting::{GradientStops, LinearGradient, TileMode},
    prelude::*,
    widgets::ImageFiltered,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct RainbowButton {
    label: String,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl RainbowButton {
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

const RADIUS: f32 = 12.0;
/// How much of the rainbow shows around the button.
const EDGE: f32 = 2.0;
const RAINBOW: [Color; 6] = [
    hex(0xff_2d_55),
    hex(0xaf_52_de),
    hex(0x34_aa_dc),
    hex(0x4c_d9_60),
    hex(0xff_cc_00),
    hex(0xff_2d_55),
];

#[derive(PartialEq)]
struct Rainbow {
    phase: f32,
}

fn draw(rainbow: &Rainbow, canvas: &mut Canvas, size: Size) {
    let whole = size.width * 2.0;
    let start = -rainbow.phase * whole;
    let mut colors = LinearGradient::new(
        Offset::new(start, 0.0),
        Offset::new(start + whole, 0.0),
        GradientStops::even(&RAINBOW),
    );
    colors.tile_mode = TileMode::Repeated;
    let shape = RRect::uniform(bounds(size, 0.0), RADIUS);
    canvas.draw_rrect(shape, &Paint::new().brush(colors));
}

fn face(label: &str, theme: &Theme, state: Interaction) -> Widget {
    let shade = match (state.pressed, state.hovered) {
        (true, _) => 20,
        (false, true) => 10,
        (false, false) => 0,
    };
    let inside: Widget = Container::new()
        .height(40.0)
        .padding(EdgeInsets::symmetric(24.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(mix(theme.primary, theme.primary_foreground, shade))
                .border_radius(BorderRadius::circular(RADIUS - EDGE)),
        )
        .child(
            Row::new([Text::new(label.to_owned())
                .style(Theme::label(theme.primary_foreground))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        )
        .into();
    let lit = Looping::new(Duration::from_secs(4), move |phase| {
        let glow = ImageFiltered::blur(9.0, filling(Rainbow { phase }, draw));
        Stack::new([
            // Below the button, and a little narrower.
            Widget::from(
                Positioned::new(Opacity::new(0.6, glow))
                    .left(20.0)
                    .right(20.0)
                    .bottom(-8.0)
                    .height(16.0),
            ),
            Positioned::fill(filling(Rainbow { phase }, draw)).into(),
            Padding::new(EdgeInsets::all(EDGE), inside.clone()).into(),
        ])
        .clip_behavior(Clip::None)
        .into()
    });
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, lit).into()
}

impl From<RainbowButton> for Widget {
    fn from(value: RainbowButton) -> Self {
        let label = value.label.clone();
        let mut button =
            Pressable::new(value.label, move |theme, state| face(&label, theme, state))
                .enabled(value.enabled)
                .radius(RADIUS);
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
