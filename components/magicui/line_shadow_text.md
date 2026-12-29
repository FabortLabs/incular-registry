# Line shadow text

Text with a shadow of slanted lines that keep moving.

```sh
cargo incular add magicui/line_shadow_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::magicui::line_shadow_text::LineShadowText;
use incular::prelude::*;

pub fn preview() -> Widget {
    LineShadowText::new("Ship fast").size(64.0).into()
}
```

## Examples

### Colour

```rust
use crate::ui::{magicui::line_shadow_text::LineShadowText, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    LineShadowText::new("Slow down")
        .shadow(hex(0xef_44_44))
        .into()
}
```

## ui/magicui/line_shadow_text.rs

```rust
//! Text with a shadow of slanted lines that keep moving.

use super::super::{
    letters::{spoken, tinted},
    motion::Looping,
    theme::Theme,
};
use incular::{
    config::Clip,
    painting::{GradientStop, GradientStops, LinearGradient, TileMode},
    prelude::*,
};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct LineShadowText {
    text: String,
    size: f32,
    shadow: Option<Color>,
}

impl LineShadowText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 48.0,
            shadow: None,
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colour of the lines. The default is that of the text.
    #[must_use]
    pub const fn shadow(mut self, color: Color) -> Self {
        self.shadow = Some(color);
        self
    }
}

/// Lines from the lower left to the upper right, `pitch` apart.
fn lines(color: Color, pitch: f32, phase: f32) -> LinearGradient {
    let clear = Color::rgba(color.red, color.green, color.blue, 0);
    let stop = |offset, color| GradientStop { offset, color };
    let stops = GradientStops::new(vec![
        stop(0.0, color),
        stop(0.45, color),
        stop(0.55, clear),
        stop(1.0, clear),
    ]);
    let start = phase * pitch;
    let mut lines = LinearGradient::new(
        Offset::new(start, start),
        Offset::new(start + pitch, start + pitch),
        stops,
    );
    lines.tile_mode = TileMode::Repeated;
    lines
}

impl From<LineShadowText> for Widget {
    fn from(value: LineShadowText) -> Self {
        Builder::new(move |context| {
            let ink = Theme::of(context).foreground;
            let shadow = value.shadow.unwrap_or(ink);
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(ink);
            let text: Self = Text::new(value.text.clone()).style(style).into();
            let (below, pitch) = (value.size * 0.06, (value.size * 0.06).max(2.0));
            let drawn = Looping::new(Duration::from_millis(1200), move |phase| {
                let shade = tinted(text.clone(), move |_| lines(shadow, pitch, phase));
                Stack::new([
                    Self::from(Transform::translation(Offset::new(below, below), shade)),
                    text.clone(),
                ])
                .clip_behavior(Clip::None)
                .into()
            });
            spoken(value.text.clone(), drawn)
        })
        .into()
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
