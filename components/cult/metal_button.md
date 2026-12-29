# Metal button

A button that looks turned from metal.

```sh
cargo incular add cult/metal_button
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, theme

## Usage

```rust
use crate::ui::cult::metal_button::MetalButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    MetalButton::new("Steel", || {}).into()
}
```

## Examples

### Gold

```rust
use crate::ui::cult::metal_button::{Metal, MetalButton};
use incular::prelude::*;

pub fn gold() -> Widget {
    MetalButton::new("Gold", || {}).metal(Metal::Gold).into()
}
```

### Bronze

```rust
use crate::ui::cult::metal_button::{Metal, MetalButton};
use incular::prelude::*;

pub fn bronze() -> Widget {
    MetalButton::new("Bronze", || {})
        .metal(Metal::Bronze)
        .into()
}
```

## ui/cult/metal_button.rs

```rust
//! A button that looks turned from metal.

use super::super::{
    drawing::{behind, bounds},
    pressable::{Interaction, Pressable},
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Metal {
    #[default]
    Steel,
    Gold,
    Bronze,
}

impl Metal {
    /// The dark and light bands, and the text.
    const fn colors(self) -> [Color; 3] {
        match self {
            Self::Steel => [hex(0xa1_a1_aa), hex(0xfa_fa_fa), hex(0x27_27_2a)],
            Self::Gold => [hex(0xc2_8a_1c), hex(0xff_f0_b8), hex(0x42_2c_06)],
            Self::Bronze => [hex(0xb0_6a_3b), hex(0xf8_d3_b0), hex(0x3b_1c_08)],
        }
    }
}

#[derive(Clone)]
pub struct MetalButton {
    label: String,
    metal: Metal,
    on_press: Rc<dyn Fn()>,
}

impl MetalButton {
    #[must_use]
    pub fn new(label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            metal: Metal::default(),
            on_press: Rc::new(on_press),
        }
    }

    #[must_use]
    pub fn metal(mut self, metal: Metal) -> Self {
        self.metal = metal;
        self
    }
}

const HEIGHT: f32 = 44.0;

#[derive(PartialEq)]
struct Face {
    metal: Metal,
    pressed: bool,
    hovered: bool,
}

fn draw(face: &Face, canvas: &mut Canvas, size: Size) {
    let [dark, light, _] = face.metal.colors();
    let shape = |inset| {
        let bounds = bounds(size, inset);
        RRect::uniform(bounds, bounds.size.height / 2.0)
    };
    let bands = |bands: [(f32, Color); 5]| {
        let stops = bands.map(|(offset, color)| GradientStop { offset, color });
        let stops = GradientStops::new(stops.to_vec());
        Paint::new().brush(LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            stops,
        ))
    };
    let edge = dark.lerp_unclamped(Color::BLACK, 0.45);
    canvas.draw_rrect(shape(0.0), &Paint::new().color(edge));
    // The rim is lit from above, the face within it from below.
    let rim = [
        (0.0, light),
        (0.3, light),
        (0.5, dark),
        (0.8, dark),
        (1.0, light),
    ];
    canvas.draw_rrect(shape(1.0), &bands(rim));
    let shine = if face.hovered { 0.5 } else { 0.25 };
    let middle = dark.lerp_unclamped(light, shine);
    let (top, bottom) = if face.pressed {
        (dark, middle)
    } else {
        (middle, light)
    };
    let inner = [
        (0.0, top),
        (0.45, middle),
        (0.5, dark),
        (0.55, middle),
        (1.0, bottom),
    ];
    canvas.draw_rrect(shape(3.0), &bands(inner));
}

fn look(label: &str, metal: Metal, state: Interaction) -> Widget {
    let [_, _, text] = metal.colors();
    let text = Text::new(label)
        .style(Theme::label(text))
        .max_lines(Some(1));
    let face = Face {
        metal,
        pressed: state.pressed,
        hovered: state.hovered,
    };
    let text = Row::new([text]).main_axis_size(MainAxisSize::Min);
    let text = Container::new()
        .height(HEIGHT)
        .padding(EdgeInsets::symmetric(24.0, 0.0))
        .child(text);
    let shadow = Color::rgba(0, 0, 0, 60);
    let shadow = BoxShadow::new(shadow, Offset::new(0.0, 2.0), 5.0, 0.0);
    let button = Container::new()
        .decoration(
            BoxDecoration::new()
                .border_radius(BorderRadius::circular(HEIGHT / 2.0))
                .box_shadow([shadow]),
        )
        .child(behind(text, face, draw));
    let size = if state.pressed { 0.98 } else { 1.0 };
    Transform::scale(size, button).into()
}

impl From<MetalButton> for Widget {
    fn from(value: MetalButton) -> Self {
        let (label, on_press) = (value.label.clone(), value.on_press);
        Pressable::new(value.label, move |_, state| {
            look(&label, value.metal, state)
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
