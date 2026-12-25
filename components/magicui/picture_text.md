# Picture text

Text cut out of a picture, or anything else that moves.

```sh
cargo incular add magicui/picture_text
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::{magicui::picture_text::PictureText, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(480.0, 200.0),
        GradientStops::even(&[hex(0x06_b6_d4), hex(0x7c_3a_ed), hex(0xf9_73_15)]),
    );
    PictureText::new("OCEAN", Container::new().background(sky))
        .size(100.0)
        .into()
}
```

## Examples

### Moving

```rust
use crate::ui::{
    magicui::{
        dither::{Dither, DitherPattern},
        picture_text::PictureText,
    },
    theme::hex,
};
use incular::prelude::*;

pub fn moving() -> Widget {
    let plasma = Dither::new(DitherPattern::Plasma)
        .dot(3.0)
        .color(hex(0xa8_55_f7));
    PictureText::new("LIVE", plasma).size(140.0).into()
}
```

## ui/magicui/picture_text.rs

```rust
//! Text cut out of a picture, or anything else that moves.

use super::super::{letters::spoken, theme::Theme};
use incular::{
    config::StackFit,
    painting::{GradientStops, LinearGradient},
    prelude::*,
    text::TextForegroundBlend,
    widgets::ShaderMask,
};

/// As large as its parent, which must bound it.
#[derive(Clone)]
pub struct PictureText {
    text: String,
    picture: Widget,
    size: f32,
    cover: Option<Color>,
}

impl PictureText {
    /// `picture` fills the letters: an image, a video or a moving pattern.
    #[must_use]
    pub fn new(text: impl Into<String>, picture: impl Into<Widget>) -> Self {
        Self {
            text: text.into(),
            picture: picture.into(),
            size: 120.0,
            cover: None,
        }
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colour around the letters. The default is that of the page.
    #[must_use]
    pub fn cover(mut self, color: Color) -> Self {
        self.cover = Some(color);
        self
    }
}

impl From<PictureText> for Widget {
    fn from(value: PictureText) -> Self {
        Builder::new(move |context| {
            let cover = value.cover.unwrap_or_else(|| Theme::of(context).background);
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::W900)
                // Takes away what it is drawn on.
                .foreground_with_blend(Color::BLACK, TextForegroundBlend::Clear);
            let letters = Center::new(
                Text::new(value.text.clone())
                    .style(style)
                    .max_lines(Some(1)),
            );
            let sheet = Container::new().color(cover).child(letters);
            // The mask changes no colour. It draws the sheet by itself, so
            // that only the sheet gets holes.
            let sheet = ShaderMask::new(
                |bounds: Rect| {
                    let white = GradientStops::even(&[Color::WHITE, Color::WHITE]);
                    let end = Offset::new(bounds.size.width, 0.0);
                    LinearGradient::new(Offset::ZERO, end, white).into()
                },
                sheet,
            );
            let layers = Stack::new([value.picture.clone(), sheet.into()]).fit(StackFit::Expand);
            spoken(value.text.clone(), ClipRect::new(layers))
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
