# Latch key

A large key that stays down until it is pressed again.

```sh
cargo incular add smoothui/latch_key
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    icons::lucide::{BELL, HOUSE},
    smoothui::latch_key::LatchKey, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let bell = LatchKey::new("Bell", Signal::new(true), |size, color| {
        vector(BELL, size, color)
    });
    let house = LatchKey::new("Lights", Signal::new(false), |size, color| {
        vector(HOUSE, size, color)
    });
    Wrap::new([bell, house]).spacing(24.0).into()
}
```

## ui/smoothui/latch_key.rs

```rust
//! A large key that stays down until it is pressed again.

use super::super::{
    drawing::fade,
    motion::{glide, turned},
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// Whether it is down is a signal you own.
#[derive(Clone)]
pub struct LatchKey {
    label: String,
    down: Signal<bool>,
    draw: Rc<dyn Fn(f32, Color) -> Widget>,
}

impl LatchKey {
    /// `draw` makes the icon on the key, given its size and colour.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        down: Signal<bool>,
        draw: impl Fn(f32, Color) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            down,
            draw: Rc::new(draw),
        }
    }

    /// The key, `down` from 0 to 1.
    fn key(&self, theme: &Theme, down: f32) -> Widget {
        let light = hex(0x0022_c55e);
        let glow = Container::new().width(36.0).height(6.0).decoration(
            BoxDecoration::new()
                .color(mix(fade(theme.foreground, 0.2), light, percent(down)))
                .border_radius(BorderRadius::circular(3.0))
                .box_shadow(vec![BoxShadow::new(
                    fade(light, down * 0.8),
                    Offset::ZERO,
                    14.0,
                    0.0,
                )]),
        );
        let colors = [theme.card, mix(theme.card, theme.muted, 100)];
        let shade = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 124.0),
            GradientStops::even(&colors),
        );
        let cap = Container::new()
            .width(128.0)
            .height(128.0)
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, fade(theme.foreground, 0.12)))
                    .border_radius(BorderRadius::circular(18.0)),
            )
            .child(ClipRRect::new(
                18.0,
                Container::new().background(shade).child(Stack::new([
                    Widget::from(Center::new((self.draw)(36.0, theme.foreground))),
                    Positioned::new(Center::new(glow).height_factor(1.0))
                        .left(0.0)
                        .right(0.0)
                        .top(18.0)
                        .into(),
                ])),
            ));
        let cap = turned(cap.into(), 0.0, (1.0 - down) * 0.14);
        let cap = Transform::translation(Offset::new(0.0, down.mul_add(9.0, -8.0)), cap);
        Container::new()
            .width(144.0)
            .height(144.0)
            .padding(EdgeInsets::all(8.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x27_27_2a))
                    .border_radius(BorderRadius::circular(26.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(cap)
            .into()
    }
}

fn percent(share: f32) -> u8 {
    (0..100)
        .rev()
        .find(|step| f32::from(*step) < share * 100.0)
        .map_or(0, |step| step + 1)
}

impl From<LatchKey> for Widget {
    fn from(value: LatchKey) -> Self {
        Builder::new(move |_| {
            let on = value.down.get();
            let (drawn, signal) = (value.clone(), value.down.clone());
            Pressable::new(value.label.clone(), move |theme, _| {
                let (drawn, theme) = (drawn.clone(), *theme);
                let to = if on { 1.0 } else { 0.0 };
                glide(to, to, Duration::from_millis(200), move |down: f32| {
                    drawn.key(&theme, down)
                })
            })
            .radius(26.0)
            .semantics(move |semantics| semantics.toggled(on))
            .on_press(move || {
                signal.set(!on);
            })
            .into()
        })
        .into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
