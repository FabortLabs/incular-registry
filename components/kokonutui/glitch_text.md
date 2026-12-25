# Glitch text

Text that breaks up now and then, like a bad signal.

```sh
cargo incular add kokonutui/glitch_text
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::kokonutui::glitch_text::GlitchText;
use incular::prelude::*;

pub fn preview() -> Widget {
    GlitchText::new("NO SIGNAL").into()
}
```

## Examples

### Stronger

```rust
use crate::ui::kokonutui::glitch_text::GlitchText;
use incular::prelude::*;

pub fn stronger() -> Widget {
    GlitchText::new("STATIC").strength(2.0).into()
}
```

## ui/kokonutui/glitch_text.rs

```rust
//! Text that breaks up now and then, like a bad signal.

use super::super::{
    drawing::scatter,
    letters::spoken,
    motion::{Looping, step},
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct GlitchText {
    text: String,
    size: f32,
    strength: f32,
    period: Duration,
}

/// The bands that move apart.
const BANDS: u16 = 7;
/// The pictures in a period, of which only some are broken.
const FRAMES: usize = 40;
const BROKEN: usize = 9;

impl GlitchText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 48.0,
            strength: 1.0,
            period: Duration::from_millis(2600),
        }
    }

    /// Defaults to 48.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How far it breaks up. Defaults to 1.
    #[must_use]
    pub const fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// The time from one burst to the next. Defaults to 2.6 seconds.
    #[must_use]
    pub const fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.25;
        let layer = |color: Color| {
            let style = Theme::title(color)
                .font_size(self.size)
                .line_height_absolute(height);
            Text::new(self.text.clone())
                .style(style)
                .max_lines(Some(1))
                .soft_wrap(false)
        };
        let whole = layer(theme.foreground);
        let parts: [(f32, Text); 3] = [
            (-1.0, layer(hex(0x00ff_2d55))),
            (1.0, layer(hex(0x0000_d4ff))),
            (0.0, layer(theme.foreground)),
        ];
        let far = self.size * 0.09 * self.strength;
        let drawn = Looping::new(self.period, move |phase| {
            let (frame, _) = step(phase, FRAMES);
            if frame >= BROKEN {
                return whole.clone().into();
            }
            let seed = u16::try_from(frame).unwrap_or(0) * 31;
            let bands = (0..BANDS).flat_map(|band| {
                let random = |salt: u16| scatter((seed + band * 7) ^ salt);
                // Some bands stay where they are.
                let shift = if random(0x3c) < 0.4 {
                    0.0
                } else {
                    (random(0x91) - 0.5) * 4.0 * far
                };
                let split = random(0x5a) * far;
                parts.iter().map(move |&(side, ref layer)| {
                    let moved = Offset::new(side.mul_add(split, shift), 0.0);
                    let moved = Transform::translation(moved, layer.clone());
                    Widget::from(ClipRect::new(moved).custom_clipper(Band(band)))
                })
            });
            Stack::new(bands).clip_behavior(Clip::None).into()
        })
        .still(0.99);
        spoken(self.text.clone(), drawn)
    }
}

/// One of the bands, with room at both sides.
#[derive(PartialEq)]
struct Band(u16);

impl CustomClipper for Band {
    fn get_clip(&self, size: Size) -> ClipShape {
        let height = size.height / f32::from(BANDS);
        let room = size.height;
        ClipShape::Rect(Rect::from_origin_size(
            Offset::new(-room, f32::from(self.0) * height),
            Size::new(room.mul_add(2.0, size.width), height),
        ))
    }
}

impl From<GlitchText> for Widget {
    fn from(value: GlitchText) -> Self {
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
