# Text highlighter

Text with a marker drawn behind it, at once or under the pointer.

```sh
cargo incular add fancy/text_highlighter
```

- Works with incular 0.1.6
- Also adds: drawing, fancy/hovering, letters, theme

## Usage

```rust
use crate::ui::fancy::text_highlighter::TextHighlighter;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextHighlighter::new("Marked from the start").into()
}
```

## Examples

### On hover

```rust
use crate::ui::fancy::text_highlighter::TextHighlighter;
use incular::prelude::*;

pub fn on_hover() -> Widget {
    TextHighlighter::new("Marked under the pointer")
        .on_hover()
        .into()
}
```

### Colour

```rust
use crate::ui::{fancy::text_highlighter::TextHighlighter, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    TextHighlighter::new("Mint, for a change")
        .color(hex(0xa7_f3_d0))
        .into()
}
```

## ui/fancy/text_highlighter.rs

```rust
//! Text with a marker drawn behind it, at once or under the pointer.

use super::{
    super::{
        drawing::behind,
        letters::{position, run},
        theme::{Theme, hex, mix},
    },
    hovering::hovering,
};
use incular::{prelude::*, widgets::BuildContext};
use std::time::Duration;

/// Keep it to a phrase: it stays on one line.
#[derive(Clone, Debug)]
pub struct TextHighlighter {
    text: String,
    on_hover: bool,
    color: Color,
    size: f32,
}

impl TextHighlighter {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            on_hover: false,
            color: hex(0x00f9_7316),
            size: 24.0,
        }
    }

    /// Draws the marker while the pointer is on the text, not at once.
    #[must_use]
    pub fn on_hover(mut self) -> Self {
        self.on_hover = true;
        self
    }

    /// The marker's colour. It is thinned with the background, so the text
    /// can still be read.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let mirrored = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let color = mix(theme.background, self.color, 35);
        let style = TextStyle::new()
            .font_size(self.size)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let text = Text::new(self.text.clone()).style(style).max_lines(Some(1));
        let on_hover = self.on_hover;
        hovering(move |changes| {
            let target = if on_hover { changes % 2 } else { 1 };
            let text = text.clone();
            run(position(target), Duration::from_millis(500), move |phase| {
                let part = Curve::EaseInOut.transform(phase.clamp(0.0, 1.0));
                behind(text.clone(), (part, color, mirrored), draw)
            })
        })
    }
}

fn draw((part, color, mirrored): &(f32, Color, bool), canvas: &mut Canvas, size: Size) {
    let width = size.width * part;
    let start = if *mirrored { size.width - width } else { 0.0 };
    let area = Rect::from_origin_size(Offset::new(start, 0.0), Size::new(width, size.height));
    canvas.draw_rect(area, &Paint::new().color(*color));
}

impl From<TextHighlighter> for Widget {
    fn from(value: TextHighlighter) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
