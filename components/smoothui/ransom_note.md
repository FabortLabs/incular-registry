# Ransom note

Words made of letters that were cut out of magazines.

```sh
cargo incular add smoothui/ransom_note
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::smoothui::ransom_note::RansomNote;
use incular::prelude::*;

pub fn preview() -> Widget {
    RansomNote::new("We have your cookies").into()
}
```

## Examples

### Another seed

The same words, cut out of other magazines.

```rust
use crate::ui::smoothui::ransom_note::RansomNote;
use incular::prelude::*;

pub fn seed() -> Widget {
    RansomNote::new("We have your cookies").seed(6).into()
}
```

## ui/smoothui/ransom_note.rs

```rust
//! Words made of letters that were cut out of magazines.

use super::super::{
    drawing::{readable, scatter},
    letters::{letters, spoken},
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{prelude::*, text::FontWeight};
use std::time::Duration;

/// The same words always look the same, unless the `seed` is another.
#[derive(Clone, Debug)]
pub struct RansomNote {
    text: String,
    seed: u16,
    size: f32,
}

const PAPERS: [Color; 7] = [
    hex(0x00fe_fce8),
    hex(0x0011_1827),
    hex(0x00dc_2626),
    hex(0x00fa_cc15),
    hex(0x00e5_e7eb),
    hex(0x001d_4ed8),
    hex(0x00fb_cfe8),
];

impl RansomNote {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            seed: 1,
            size: 34.0,
        }
    }

    #[must_use]
    pub const fn seed(mut self, seed: u16) -> Self {
        self.seed = seed;
        self
    }

    /// The size of the letters, more or less. Defaults to 34.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn scrap(&self, letter: &str, index: u16) -> Widget {
        let own = self
            .seed
            .wrapping_mul(97)
            .wrapping_add(index.wrapping_mul(11));
        let random = move |salt: u16| scatter(own ^ salt);
        let paper = PAPERS
            .iter()
            .enumerate()
            .max_by(|(one, _), (two, _)| {
                let score = |index: usize| random(u16::try_from(index).unwrap_or(0) * 31 + 400);
                score(*one).total_cmp(&score(*two))
            })
            .map_or(Color::WHITE, |(_, paper)| *paper);
        let size = random(0x11).mul_add(0.5, 0.8) * self.size;
        let letter = if random(0x2b) > 0.5 {
            letter.to_uppercase()
        } else {
            letter.to_lowercase()
        };
        let weight = if random(0x65) > 0.4 {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        let style = Theme::title(readable(paper))
            .font_size(size)
            .font_weight(weight)
            .line_height_absolute(size * 1.1);
        let style = if random(0x71) > 0.6 {
            Theme::mono(style)
        } else {
            style
        };
        let sides = random(0x3d).mul_add(7.0, 4.0);
        let scrap = Container::new()
            .padding(EdgeInsets::symmetric(sides, random(0x53).mul_add(5.0, 1.0)))
            .decoration(
                BoxDecoration::new()
                    .color(paper)
                    .box_shadow(Theme::elevation()),
            )
            .child(Text::new(letter).style(style));
        let turn = (random(0x1f) - 0.5) * 0.3;
        let time = Duration::from_secs_f32(random(0x59).mul_add(2.0, 3.0));
        let swing = Looping::new(time, move |phase| {
            let sway = (phase * std::f32::consts::TAU).sin() * 0.035;
            Transform::rotation(turn + sway, scrap.clone()).into()
        });
        let up = random(0x47) * 8.0;
        Padding::new(EdgeInsets::only(0.0, up, 0.0, 8.0 - up), swing).into()
    }
}

impl From<RansomNote> for Widget {
    fn from(value: RansomNote) -> Self {
        let mut index = 0_u16;
        let words: Vec<Self> = value
            .text
            .split_whitespace()
            .map(|word| {
                let scraps = letters(word);
                let scraps = scraps.iter().map(|letter| {
                    index = index.wrapping_add(1);
                    value.scrap(letter, index)
                });
                Row::new(scraps.collect::<Vec<_>>())
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(1.0)
                    .into()
            })
            .collect();
        let words = Wrap::new(words)
            .spacing(value.size * 0.5)
            .run_spacing(4.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        spoken(value.text, words)
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
