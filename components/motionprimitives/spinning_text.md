# Spinning text

Text along a circle that turns.

```sh
cargo incular add motionprimitives/spinning_text
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::motionprimitives::spinning_text::SpinningText;
use incular::prelude::*;

pub fn preview() -> Widget {
    SpinningText::new("made by hand • built to last • ")
        .radius(70.0)
        .size(18.0)
        .into()
}
```

## Examples

### Reverse

```rust
use crate::ui::motionprimitives::spinning_text::SpinningText;
use incular::prelude::*;

pub fn reverse() -> Widget {
    SpinningText::new("the other way around • ")
        .radius(60.0)
        .reverse(true)
        .into()
}
```

## ui/motionprimitives/spinning_text.rs

```rust
//! Text along a circle that turns.

use super::super::{
    letters::{letters, position, spoken},
    motion::Looping,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::TAU, time::Duration};

/// Letters are spread evenly, so end the text with a separator. Scripts whose
/// letters connect do not work on a circle.
#[derive(Clone, Debug)]
pub struct SpinningText {
    text: String,
    radius: f32,
    size: f32,
    period: Duration,
    reverse: bool,
}

impl SpinningText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            radius: 60.0,
            size: 14.0,
            period: Duration::from_secs(10),
            reverse: false,
        }
    }

    /// The radius of the circle the letters stand on.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The font size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How long one turn takes.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = TextStyle::new()
            .font_size(self.size)
            .line_height_absolute(self.size * 1.5)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let side = 2.0 * self.size.mul_add(1.5, self.radius);
        let letters = letters(&self.text);
        let share = TAU / position(letters.len().max(1));
        // Each letter has a layer as large as the circle, turned around the
        // middle of it.
        let layers = letters.into_iter().enumerate().map(|(index, letter)| {
            let letter = Text::new(letter).style(style.clone()).max_lines(Some(1));
            let layer = SizedBox::new()
                .width(side)
                .height(side)
                .child(Align::new(Alignment::TOP_CENTER, letter));
            Transform::rotation(position(index) * share, layer)
        });
        let circle: Widget = Stack::new(layers).clip_behavior(Clip::None).into();
        let turn = if self.reverse { -TAU } else { TAU };
        let turning = Looping::new(self.period, move |phase| {
            Transform::rotation(phase * turn, circle.clone()).into()
        });
        let sized = SizedBox::new().width(side).height(side).child(turning);
        spoken(self.text.clone(), sized)
    }
}

impl From<SpinningText> for Widget {
    fn from(value: SpinningText) -> Self {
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
