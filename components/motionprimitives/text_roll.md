# Text roll

Text whose letters roll in one by one, like the sides of a drum.

```sh
cargo incular add motionprimitives/text_roll
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::motionprimitives::text_roll::TextRoll;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextRoll::new("Rolling along").into()
}
```

## Examples

### Slower

```rust
use crate::ui::motionprimitives::text_roll::TextRoll;
use incular::prelude::*;
use std::time::Duration;

pub fn slower() -> Widget {
    TextRoll::new("Take it slow")
        .each(Duration::from_millis(180))
        .into()
}
```

## ui/motionprimitives/text_roll.rs

```rust
//! Text whose letters roll in one by one, like the sides of a drum.

use super::super::{
    letters::{Split, Stagger, count, lay_out, run, spoken},
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::FRAC_PI_2, time::Duration};

/// It rolls when it is first shown, and again for another text.
#[derive(Clone, Debug)]
pub struct TextRoll {
    text: String,
    size: f32,
    each: Duration,
}

impl TextRoll {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: 36.0,
            each: Duration::from_millis(60),
        }
    }

    /// Defaults to 36.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long after its neighbour each letter starts. Defaults to 60 ms.
    #[must_use]
    pub fn each(mut self, delay: Duration) -> Self {
        self.each = delay;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let height = self.size * 1.3;
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(height);
        let stagger = Stagger {
            each: self.each,
            own: Duration::from_millis(500),
            count: count(&self.text, Split::Letters),
        };
        let text = self.text.clone();
        let drawn = run(1.0, stagger.total(), move |phase| {
            lay_out(&text, Split::Letters, &style, |index, letter| {
                let turn = stagger.at(phase, index) * FRAC_PI_2;
                // Two sides of a drum: one goes away as the other comes.
                let side = |across: f32, down: f32| {
                    let flat = Transform::scale_non_uniform(1.0, across.max(0.001), letter.clone());
                    let moved = Transform::translation(Offset::new(0.0, down * height / 2.0), flat);
                    Widget::from(Opacity::new(across.clamp(0.0, 1.0), moved))
                };
                let going = side(turn.cos(), -turn.sin());
                let coming = side(turn.sin(), turn.cos());
                Stack::new([going, coming]).clip_behavior(Clip::None).into()
            })
        });
        let drawn = drawn.with_key(ValueKey::new(self.text.clone()));
        spoken(self.text.clone(), drawn)
    }
}

impl From<TextRoll> for Widget {
    fn from(value: TextRoll) -> Self {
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
