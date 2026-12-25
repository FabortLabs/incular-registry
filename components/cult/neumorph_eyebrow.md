# Neumorph eyebrow

A small raised label over a heading.

```sh
cargo incular add cult/neumorph_eyebrow
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::cult::neumorph_eyebrow::NeumorphEyebrow;
use incular::prelude::*;

pub fn preview() -> Widget {
    NeumorphEyebrow::new("New in this version").into()
}
```

## Examples

### Tones

```rust
use crate::ui::cult::neumorph_eyebrow::{EyebrowTone, NeumorphEyebrow};
use incular::prelude::*;

pub fn tones() -> Widget {
    let tones = [
        ("Neutral", EyebrowTone::Neutral),
        ("Blue", EyebrowTone::Blue),
        ("Green", EyebrowTone::Green),
    ];
    Row::new(tones.map(|(name, tone)| NeumorphEyebrow::new(name).tone(tone)))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
```

## ui/cult/neumorph_eyebrow.rs

```rust
//! A small raised label over a heading.

use super::super::theme::{Theme, hex, mix};
use incular::prelude::*;

/// The colour of the label.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EyebrowTone {
    #[default]
    Neutral,
    Blue,
    Green,
}

impl EyebrowTone {
    fn color(self, theme: &Theme) -> Color {
        match self {
            Self::Neutral => theme.foreground,
            Self::Blue => hex(0x25_63_eb),
            Self::Green => hex(0x05_96_69),
        }
    }
}

#[derive(Clone, Debug)]
pub struct NeumorphEyebrow {
    text: String,
    tone: EyebrowTone,
}

impl NeumorphEyebrow {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: EyebrowTone::default(),
        }
    }

    #[must_use]
    pub fn tone(mut self, tone: EyebrowTone) -> Self {
        self.tone = tone;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let tone = self.tone.color(theme);
        let face = mix(theme.background, tone, 6);
        let edge = mix(theme.background, tone, 22);
        let shadow = |y, blur, light| {
            let color = Color::rgba(0, 0, 0, light);
            BoxShadow::new(color, Offset::new(0.0, y), blur, 0.0)
        };
        let text = Text::new(self.text.clone())
            .style(Theme::small(mix(tone, theme.foreground, 40)).font_weight(FontWeight::MEDIUM))
            .max_lines(Some(1));
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(face)
                    .border(Border::new(1.0, edge))
                    .border_radius(BorderRadius::circular(999.0))
                    .box_shadow([shadow(1.0, 1.0, 28), shadow(3.0, 6.0, 20)]),
            )
            .child(text)
            .into()
    }
}

impl From<NeumorphEyebrow> for Widget {
    fn from(value: NeumorphEyebrow) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
