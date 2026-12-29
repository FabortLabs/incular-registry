# Cosmic button

A button with a night sky in it, and a light that runs around it.

```sh
cargo incular add cult/cosmic_button
```

- Works with incular 0.1.6
- Also adds: drawing, magicui/border_beam, motion, pressable, theme

## Usage

```rust
use crate::ui::cult::cosmic_button::CosmicButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    CosmicButton::new("Look up tonight", || {}).into()
}
```

## ui/cult/cosmic_button.rs

```rust
//! A button with a night sky in it, and a light that runs around it.

use super::super::{
    drawing::{behind, fade, scatter},
    magicui::border_beam::BorderBeam,
    motion::Looping,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

#[derive(Clone)]
pub struct CosmicButton {
    label: String,
    on_press: Rc<dyn Fn()>,
}

impl CosmicButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            on_press: Rc::new(on_press),
        }
    }
}

const HEIGHT: f32 = 44.0;

#[derive(PartialEq)]
struct Sky {
    phase: f32,
    hovered: bool,
}

fn draw(sky: &Sky, canvas: &mut Canvas, size: Size) {
    const STARS: u16 = 28;
    let colors = if sky.hovered {
        [hex(0x31_2e_81), hex(0x4c_1d_95)]
    } else {
        [hex(0x1e_1b_4b), hex(0x2e_10_65)]
    };
    let night = LinearGradient::new(
        Offset::ZERO,
        Offset::new(size.width, size.height),
        GradientStops::even(&colors),
    );
    let shape = Rect::from_origin_size(Offset::ZERO, size);
    let shape = RRect::uniform(shape, size.height / 2.0);
    canvas.draw_rrect(shape, &Paint::new().brush(night));
    canvas.save();
    canvas.clip_rrect(shape, true);
    for star in 0..STARS {
        let part = |seed: u16| scatter(star * 3 + seed);
        // They drift, and come in again at the other side.
        let x = (part(0) + sky.phase).fract() * size.width;
        let at = Offset::new(x, part(1) * size.height);
        let blink = (sky.phase.mul_add(4.0, part(2)) * TAU).sin();
        let light = 0.3_f32.mul_add(blink, 0.6);
        let radius = part(2).mul_add(0.8, 0.5);
        canvas.draw_circle(at, radius, &Paint::new().color(fade(Color::WHITE, light)));
    }
    canvas.restore();
}

impl From<CosmicButton> for Widget {
    fn from(value: CosmicButton) -> Self {
        let (label, on_press) = (value.label.clone(), value.on_press);
        Pressable::new(value.label, move |_, state| {
            let text = Text::new(label.clone())
                .style(Theme::label(Color::WHITE))
                .max_lines(Some(1));
            let text = Container::new()
                .height(HEIGHT)
                .padding(EdgeInsets::symmetric(24.0, 0.0))
                .child(Row::new([text]).main_axis_size(MainAxisSize::Min));
            let hovered = state.hovered;
            let sky = Looping::new(Duration::from_secs(24), move |phase| {
                behind(text.clone(), Sky { phase, hovered }, draw)
            });
            let button = BorderBeam::new(sky)
                .radius(HEIGHT / 2.0)
                .length(60.0)
                .width(1.5)
                .colors(hex(0xc4_b5_fd), hex(0x67_e8_f9))
                .period(Duration::from_secs(4));
            let size = if state.pressed { 0.97 } else { 1.0 };
            Transform::scale(size, button).into()
        })
        .radius(HEIGHT / 2.0)
        .on_press(move || on_press())
        .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
