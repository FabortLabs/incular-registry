# Extruded text

Solid letters, whose sides turn away from the pointer.

```sh
cargo incular add kokonutui/extruded_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, pointer, theme

## Usage

```rust
use crate::ui::kokonutui::extruded_text::ExtrudedText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ExtrudedText::new("Solid").into()
}
```

## Examples

### Coloured sides

```rust
use crate::ui::{kokonutui::extruded_text::ExtrudedText, theme::hex};
use incular::prelude::*;

pub fn accent() -> Widget {
    ExtrudedText::new("Deeper")
        .accent(hex(0x00f9_7316))
        .depth(22)
        .into()
}
```

## ui/kokonutui/extruded_text.rs

```rust
//! Solid letters, whose sides turn away from the pointer.

use super::super::letters::spoken;
use super::super::{
    motion::glide,
    pointer::leaning,
    theme::{Theme, mix},
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ExtrudedText {
    text: String,
    size: f32,
    depth: u8,
    accent: Option<Color>,
}

impl ExtrudedText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 64.0,
            depth: 14,
            accent: None,
        }
    }

    /// Defaults to 64.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How deep the letters are. Defaults to 14.
    #[must_use]
    pub const fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// The colour of the sides. Defaults to a grey.
    #[must_use]
    pub const fn accent(mut self, accent: Color) -> Self {
        self.accent = Some(accent);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = |color: Color| {
            Theme::title(color)
                .font_size(self.size)
                .line_height_absolute(self.size * 1.15)
        };
        let side = self.accent.unwrap_or(theme.muted_foreground);
        let dark = mix(side, Color::BLACK, 45);
        let (depth, text) = (self.depth, self.text.clone());
        let layer = move |style: TextStyle| Text::new(text.clone()).style(style);
        let front = layer(style(theme.foreground));
        // From the deepest one to the front.
        let layers: Vec<(f32, Text)> = (1..=depth)
            .rev()
            .map(|at| {
                let share = u32::from(at) * 100 / u32::from(depth);
                let color = mix(side, dark, u8::try_from(share).unwrap_or(100));
                (f32::from(at), layer(style(color)))
            })
            .collect();
        let drawn = leaning(move |at| {
            // Without a pointer, the light comes from the top left.
            let to = at.map_or(Offset::new(0.6, 0.7), |at| {
                let share = at.share();
                Offset::new(-share.x, -share.y)
            });
            let (layers, front) = (layers.clone(), front.clone());
            glide(to, to, Duration::from_millis(250), move |to: Offset| {
                let layers = layers.iter().map(|(deep, layer)| {
                    let away = Offset::new(to.x * deep, to.y * deep);
                    Widget::from(Transform::translation(away, layer.clone()))
                });
                Stack::new(layers.chain([front.clone().into()]))
                    .clip_behavior(Clip::None)
                    .into()
            })
        });
        let room = EdgeInsets::all(f32::from(self.depth));
        spoken(self.text.clone(), Padding::new(room, drawn))
    }
}

impl From<ExtrudedText> for Widget {
    fn from(value: ExtrudedText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
