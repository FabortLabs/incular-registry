# Texture button

A button with a fine light edge and a shaded face.

```sh
cargo incular add cult/texture_button
```

- Works with incular 0.1.6
- Also adds: cult/shade, drawing, pressable, theme

## Usage

```rust
use crate::ui::cult::texture_button::TextureButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextureButton::new("Save").on_press(|| {}).into()
}
```

## Examples

### Accent

```rust
use crate::ui::cult::texture_button::{TextureButton, TextureVariant};
use incular::prelude::*;

pub fn accent() -> Widget {
    TextureButton::new("Upgrade")
        .variant(TextureVariant::Accent)
        .on_press(|| {})
        .into()
}
```

### Secondary

```rust
use crate::ui::cult::texture_button::{TextureButton, TextureVariant};
use incular::prelude::*;

pub fn secondary() -> Widget {
    TextureButton::new("Cancel")
        .variant(TextureVariant::Secondary)
        .on_press(|| {})
        .into()
}
```

### Destructive

```rust
use crate::ui::cult::texture_button::{TextureButton, TextureVariant};
use incular::prelude::*;

pub fn destructive() -> Widget {
    TextureButton::new("Delete")
        .variant(TextureVariant::Destructive)
        .on_press(|| {})
        .into()
}
```

### Disabled

```rust
use crate::ui::cult::texture_button::TextureButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    TextureButton::new("Not yet").enabled(false).into()
}
```

## ui/cult/texture_button.rs

```rust
//! A button with a fine light edge and a shaded face.

use super::{
    super::{
        drawing::fade,
        pressable::{Interaction, Pressable},
        theme::{Theme, hex, mix},
    },
    shade::{Layer, is_dark, shade},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextureVariant {
    #[default]
    Primary,
    Accent,
    /// For actions that delete or cannot be undone.
    Destructive,
    Secondary,
}

impl TextureVariant {
    /// The edge and the face, each from top to bottom, and the text.
    const fn colors(self, dark: bool) -> ([Color; 2], [Color; 2], Color) {
        let (white, black) = (Color::WHITE, Color::BLACK);
        match (self, dark) {
            (Self::Primary, false) => ([hex(0x5c_5c_5c), black], [hex(0x2e_2e_2e), black], white),
            (Self::Primary, true) => (
                [white, hex(0xcc_cc_cc)],
                [hex(0xe5_e5_e5), hex(0xfa_fa_fa)],
                black,
            ),
            (Self::Accent, _) => (
                [hex(0xa5_b4_fc), hex(0x63_66_f1)],
                [hex(0x63_66_f1), hex(0x4f_46_e5)],
                white,
            ),
            (Self::Destructive, _) => (
                [hex(0xfc_a5_a5), hex(0xdc_26_26)],
                [hex(0xdc_26_26), hex(0xb9_1c_1c)],
                white,
            ),
            (Self::Secondary, false) => (
                [white, hex(0xf5_f5_f5)],
                [hex(0xf7_f7_f7), hex(0xec_ec_ec)],
                hex(0x26_26_26),
            ),
            (Self::Secondary, true) => (
                [hex(0x52_52_52), hex(0x40_40_40)],
                [hex(0x2e_2e_2e), hex(0x35_35_35)],
                hex(0xf5_f5_f5),
            ),
        }
    }
}

#[derive(Clone)]
pub struct TextureButton {
    label: String,
    variant: TextureVariant,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl TextureButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: TextureVariant::default(),
            enabled: true,
            on_press: None,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: TextureVariant) -> Self {
        self.variant = variant;
        self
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

fn draw(theme: &Theme, label: &str, variant: TextureVariant, state: Interaction) -> Widget {
    let (edge, face, text) = variant.colors(is_dark(theme));
    let shift = match (state.pressed, state.hovered) {
        (true, _) => 16,
        (false, true) => 8,
        (false, false) => 0,
    };
    let [top, bottom] = face.map(|color| mix(color, text, shift));
    let outline = fade(Color::BLACK, 0.2);
    let layers = [
        Layer::new(0.0, outline, outline),
        Layer::new(1.0, edge[0], edge[1]),
        Layer::new(1.0, top, bottom),
    ];
    let content = Container::new()
        .height(40.0)
        .padding(EdgeInsets::symmetric(18.0, 0.0))
        .child(
            Row::new([Text::new(label)
                .style(Theme::label(text))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        );
    let opacity = if state.enabled { 1.0 } else { 0.5 };
    Opacity::new(opacity, shade(RADIUS, layers, content)).into()
}

impl From<TextureButton> for Widget {
    fn from(value: TextureButton) -> Self {
        let (label, variant) = (value.label.clone(), value.variant);
        let mut pressable = Pressable::new(value.label, move |theme, state| {
            draw(theme, &label, variant, state)
        })
        .radius(RADIUS)
        .enabled(value.enabled);
        if let Some(on_press) = value.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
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
