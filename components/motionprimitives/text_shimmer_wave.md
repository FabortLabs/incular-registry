# Text shimmer wave

Text with a wave that lifts and lights its letters in turn.

```sh
cargo incular add motionprimitives/text_shimmer_wave
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::motionprimitives::text_shimmer_wave::TextShimmerWave;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextShimmerWave::new("Creating the perfect plan").into()
}
```

## ui/motionprimitives/text_shimmer_wave.rs

```rust
//! Text with a wave that lifts and lights its letters in turn.

use super::super::{
    letters::{Split, count, lay_out, position, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct TextShimmerWave {
    text: String,
    period: Duration,
    size: f32,
}

impl TextShimmerWave {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            period: Duration::from_millis(1500),
            size: 24.0,
        }
    }

    /// How long the wave takes to pass.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// How many letters the wave reaches on either side.
        const REACH: f32 = 4.0;
        let (text, theme, size) = (self.text.clone(), *theme, self.size);
        let length = position(count(&text, Split::Letters));
        let wave = Looping::new(self.period, move |phase| {
            let crest = phase.mul_add(2.0f32.mul_add(REACH, length), -REACH);
            let style = TextStyle::new()
                .font_size(size)
                .font_weight(FontWeight::MEDIUM);
            lay_out(&text, Split::Letters, &style, |index, letter| {
                let near = (1.0 - (position(index) - crest).abs() / REACH).max(0.0);
                let near = Curve::EaseInOut.transform(near);
                let color = theme
                    .muted_foreground
                    .lerp_unclamped(theme.foreground, near);
                let letter = letter.style(style.clone().color(color));
                let lifted = Offset::new(near * 0.05 * size, near * -0.15 * size);
                Transform::translation(lifted, Transform::scale(near.mul_add(0.1, 1.0), letter))
                    .into()
            })
        })
        .still(0.5);
        spoken(self.text.clone(), wave)
    }
}

impl From<TextShimmerWave> for Widget {
    fn from(value: TextShimmerWave) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
