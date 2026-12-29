# Dia text reveal

Text that a band of colours uncovers.

```sh
cargo incular add magicui/dia_text_reveal
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::magicui::dia_text_reveal::DiaTextReveal;
use incular::prelude::*;

pub fn preview() -> Widget {
    DiaTextReveal::new(["Write in colour", "Think in colour", "Dream in colour"]).into()
}
```

## Examples

### Once

One text comes in when it is first shown, and stays.

```rust
use crate::ui::magicui::dia_text_reveal::DiaTextReveal;
use incular::prelude::*;

pub fn once() -> Widget {
    DiaTextReveal::new(["Here to stay"]).into()
}
```

## ui/magicui/dia_text_reveal.rs

```rust
//! Text that a band of colours uncovers.

use super::super::{
    letters::{position, run, spoken, tinted},
    motion::{Looping, step},
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug)]
pub struct DiaTextReveal {
    texts: Rc<[String]>,
    colors: Rc<[Color]>,
    size: f32,
    duration: Duration,
}

impl DiaTextReveal {
    /// More than one text takes turns.
    #[must_use]
    pub fn new(texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            texts: texts.into_iter().map(Into::into).collect(),
            colors: Rc::new([
                hex(0xc6_79_c4),
                hex(0xfa_3d_1d),
                hex(0xff_b0_05),
                hex(0xe1_e1_fe),
                hex(0x03_58_f7),
            ]),
            size: 36.0,
            duration: Duration::from_millis(1500),
        }
    }

    /// The colours of the band.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// The font size.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long the band takes to cross the text.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

/// From left to right: the text as it stays, the band, and nothing yet.
fn band(ink: Color, colors: &[Color], phase: f32) -> GradientStops {
    const WIDTH: f32 = 0.35;
    let head = phase * (1.0 + WIDTH);
    let clear = Color::rgba(ink.red, ink.green, ink.blue, 0);
    let last = position(colors.len()) + 1.0;
    let stops = std::iter::once(ink)
        .chain(colors.iter().copied())
        .chain(std::iter::once(clear))
        .enumerate()
        .map(|(index, color)| {
            let part = position(index) / last;
            let offset = part.mul_add(WIDTH, head - WIDTH).clamp(0.0, 1.0);
            GradientStop { offset, color }
        });
    GradientStops::new(stops.collect())
}

impl From<DiaTextReveal> for Widget {
    fn from(value: DiaTextReveal) -> Self {
        Builder::new(move |context| {
            let ink = Theme::of(context).foreground;
            let style = TextStyle::new()
                .font_size(value.size)
                .font_weight(FontWeight::BOLD)
                .color(ink);
            let (texts, colors) = (value.texts.clone(), value.colors.clone());
            let shown = move |index: usize, phase: f32| {
                let text = texts.get(index).cloned().unwrap_or_default();
                let text = Text::new(text).style(style.clone());
                if phase >= 1.0 {
                    return text.into();
                }
                let colors = colors.clone();
                tinted(text, move |size| {
                    let stops = band(ink, &colors, phase);
                    LinearGradient::new(Offset::ZERO, Offset::new(size.width, 0.0), stops)
                })
            };
            let drawn = if value.texts.len() > 1 {
                /// How much of a text's time the band takes.
                const PART: f32 = 0.4;
                let count = u32::try_from(value.texts.len()).unwrap_or(u32::MAX);
                let period = value.duration.div_f32(PART).saturating_mul(count);
                let texts = value.texts.len();
                Looping::new(period, move |phase| {
                    let (index, part) = step(phase, texts);
                    shown(index, (part / PART).min(1.0))
                })
                .still(PART / position(value.texts.len()))
                .into()
            } else {
                run(1.0, value.duration, move |phase| shown(0, phase))
            };
            spoken(value.texts.join(", "), drawn)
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
