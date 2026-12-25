# Comic text

A shout from a comic: outlined letters filled with dots.

```sh
cargo incular add magicui/comic_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, theme

## Usage

```rust
use crate::ui::magicui::comic_text::ComicText;
use incular::prelude::*;

pub fn preview() -> Widget {
    ComicText::new("BOOM!").into()
}
```

## Examples

### Colours

```rust
use crate::ui::{magicui::comic_text::ComicText, theme::hex};
use incular::prelude::*;

pub fn colors() -> Widget {
    ComicText::new("SPLASH!")
        .colors(hex(0x67_e8_f9), hex(0x25_63_eb))
        .size(48.0)
        .into()
}
```

## ui/magicui/comic_text.rs

```rust
//! A shout from a comic: outlined letters filled with dots.

use super::super::{
    drawing::{filling, scatter, stroke},
    letters::{run, spoken, tinted},
    theme::hex,
};
use incular::{
    config::Clip,
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::{f32::consts::PI, time::Duration};

#[derive(Clone, Debug)]
pub struct ComicText {
    text: String,
    size: f32,
    colors: [Color; 2],
}

impl ComicText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 64.0,
            colors: [hex(0xfa_cc_15), hex(0xef_44_44)],
        }
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colours of the letters, from top to bottom.
    #[must_use]
    pub const fn colors(mut self, top: Color, bottom: Color) -> Self {
        self.colors = [top, bottom];
        self
    }
}

#[derive(PartialEq)]
struct Rays;

/// Short strokes around the word.
fn draw(_: &Rays, canvas: &mut Canvas, size: Size) {
    const COUNT: u16 = 18;
    for index in 0..COUNT {
        let (sin, cos) = (f32::from(index) / f32::from(COUNT) * 2.0 * PI).sin_cos();
        let at = |far: f32| {
            Offset::new(
                (cos * size.width / 2.0).mul_add(far, size.width / 2.0),
                (sin * size.height / 2.0).mul_add(far, size.height / 2.0),
            )
        };
        let length = scatter(index).mul_add(0.12, 0.08);
        let paint = stroke(hex(0x18_18_1b), 3.0);
        canvas.draw_line(at(1.15), at(1.15 + length), &paint);
    }
}

fn letters(value: &ComicText) -> Widget {
    let style = |color: Color| {
        TextStyle::new()
            .font_size(value.size)
            .font_weight(FontWeight::W900)
            .letter_spacing(value.size * 0.04)
            .color(color)
    };
    let text = |style: TextStyle| Text::new(value.text.clone()).style(style);
    let ink = hex(0x18_18_1b);
    let outline = stroke(ink, value.size * 0.12);
    let plain = style(ink);
    let outline = plain.clone().try_foreground_paint(outline).unwrap_or(plain);
    let below = value.size * 0.07;
    let shadow = Transform::translation(Offset::new(below, below), text(outline.clone()));
    let [top, bottom] = value.colors;
    let filled = tinted(text(style(ink)), move |size| {
        let stops = GradientStops::even(&[top, bottom]);
        LinearGradient::new(Offset::ZERO, Offset::new(0.0, size.height), stops)
    });
    Stack::new([
        Widget::from(Positioned::fill(filling(Rays, draw))),
        shadow.into(),
        text(outline).into(),
        filled,
    ])
    .clip_behavior(Clip::None)
    .into()
}

impl From<ComicText> for Widget {
    fn from(value: ComicText) -> Self {
        let word = letters(&value);
        // It bounces in when it is first shown.
        let landing = run(1.0, Duration::from_millis(500), move |phase| {
            let size = Curve::EaseOutBack.transform(phase).max(0.01);
            let turned = Transform::rotation(-0.07, Transform::scale(size, word.clone()));
            Opacity::new((phase * 3.0).min(1.0), turned).into()
        });
        spoken(value.text, landing)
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
