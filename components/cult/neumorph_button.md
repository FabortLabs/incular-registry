# Neumorph button

A button that stands out of the page and sinks when pressed.

```sh
cargo incular add cult/neumorph_button
```

- Works with incular 0.1.6
- Also adds: cult/shade, drawing, pressable, theme

## Usage

```rust
use crate::ui::cult::neumorph_button::NeumorphButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    NeumorphButton::new("Save").on_press(|| {}).into()
}
```

## Examples

### Primary

```rust
use crate::ui::cult::neumorph_button::{Intent, NeumorphButton};
use incular::prelude::*;

pub fn primary() -> Widget {
    NeumorphButton::new("Share")
        .intent(Intent::Primary)
        .on_press(|| {})
        .into()
}
```

### Light

```rust
use crate::ui::cult::neumorph_button::{Intent, NeumorphButton};
use incular::prelude::*;

pub fn light() -> Widget {
    NeumorphButton::new("Cancel")
        .intent(Intent::Light)
        .on_press(|| {})
        .into()
}
```

### Danger

```rust
use crate::ui::cult::neumorph_button::{Intent, NeumorphButton};
use incular::prelude::*;

pub fn danger() -> Widget {
    NeumorphButton::new("Delete")
        .intent(Intent::Danger)
        .on_press(|| {})
        .into()
}
```

### Disabled

```rust
use crate::ui::cult::neumorph_button::NeumorphButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    NeumorphButton::new("Not yet").enabled(false).into()
}
```

## ui/cult/neumorph_button.rs

```rust
//! A button that stands out of the page and sinks when pressed.

use super::{
    super::{
        drawing::fade,
        pressable::{Interaction, Pressable},
        theme::{Theme, hex, mix},
    },
    shade::{Layer, shade},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Intent {
    #[default]
    Dark,
    Primary,
    Light,
    /// For actions that delete or cannot be undone.
    Danger,
}

impl Intent {
    /// The face, the side below it and the text.
    const fn colors(self) -> [Color; 3] {
        match self {
            Self::Dark => [hex(0x36_32_2f), hex(0x17_13_10), Color::WHITE],
            Self::Primary => [hex(0x1d_6a_d6), hex(0x14_4f_a3), Color::WHITE],
            Self::Light => [Color::WHITE, hex(0xd6_d6_d6), hex(0x36_32_2f)],
            Self::Danger => [hex(0xc9_37_2c), hex(0x8f_22_1a), Color::WHITE],
        }
    }
}

#[derive(Clone)]
pub struct NeumorphButton {
    label: String,
    intent: Intent,
    enabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl NeumorphButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            intent: Intent::default(),
            enabled: true,
            on_press: None,
        }
    }

    #[must_use]
    pub fn intent(mut self, intent: Intent) -> Self {
        self.intent = intent;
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

const RADIUS: f32 = 10.0;

fn draw(label: &str, intent: Intent, state: Interaction) -> Widget {
    let [face, side, text] = intent.colors();
    let (face, depth, blur) = match (state.pressed, state.hovered) {
        (true, _) => (mix(face, side, 50), 1.5, 2.0),
        (false, true) => (mix(face, text, 8), 3.0, 8.0),
        (false, false) => (face, 2.5, 6.0),
    };
    let content = Container::new()
        .height(38.0)
        .padding(EdgeInsets::symmetric(18.0, 0.0))
        .child(
            Row::new([Text::new(label)
                .style(Theme::label(text))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        );
    // Without a line at the sides, the light one would vanish on a white page.
    let side_line = if intent == Intent::Light { 1.0 } else { 0.0 };
    let layers = [
        Layer::new(0.0, side, side),
        Layer {
            inset: [side_line, depth],
            colors: [face; 2],
        },
    ];
    let shadow = BoxShadow::new(fade(Color::BLACK, 0.25), Offset::new(0.0, 1.0), blur, 0.0);
    let button = Container::new()
        .decoration(
            BoxDecoration::new()
                .border_radius(BorderRadius::circular(RADIUS))
                .box_shadow([shadow]),
        )
        .child(shade(RADIUS, layers, content));
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, button).into()
}

impl From<NeumorphButton> for Widget {
    fn from(value: NeumorphButton) -> Self {
        let (label, intent) = (value.label.clone(), value.intent);
        let mut pressable =
            Pressable::new(value.label, move |_, state| draw(&label, intent, state))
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
