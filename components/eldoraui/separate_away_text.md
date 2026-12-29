# Separate away text

Two lines that appear as one and then draw apart.

```sh
cargo incular add eldoraui/separate_away_text
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::eldoraui::separate_away_text::SeparateAwayText;
use incular::prelude::*;

pub fn preview() -> Widget {
    SeparateAwayText::new("Here comes", "the rain").into()
}
```

## ui/eldoraui/separate_away_text.rs

```rust
//! Two lines that appear as one and then draw apart.

use super::super::{
    letters::{run, spoken},
    theme::Theme,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SeparateAwayText {
    lines: [String; 2],
    size: f32,
    apart: f32,
}

impl SeparateAwayText {
    #[must_use]
    pub fn new(upper: impl Into<String>, lower: impl Into<String>) -> Self {
        Self {
            lines: [upper.into(), lower.into()],
            size: 44.0,
            apart: 16.0,
        }
    }

    /// Defaults to 44.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The space that comes between the lines. Defaults to 16.
    #[must_use]
    pub const fn apart(mut self, space: f32) -> Self {
        self.apart = space;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = Theme::title(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.2);
        let lines = self.lines.clone();
        // Half of the space that opens, and half a line that they overlap.
        let (gap, over) = (self.apart / 2.0, self.size * 0.5);
        let drawn = run(1.0, Duration::from_millis(1500), move |phase| {
            let part = Curve::EaseOutCubic.transform(phase);
            let away = (1.0 - part) * (gap + over);
            let line = |line: usize, away: f32| {
                let text = Text::new(lines[line].clone()).style(style.clone());
                Transform::translation(Offset::new(0.0, away), text)
            };
            let lines = Column::new([line(0, away), line(1, -away)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(gap * 2.0);
            Opacity::new(part, lines).into()
        });
        spoken(self.lines.join(" "), drawn)
    }
}

impl From<SeparateAwayText> for Widget {
    fn from(value: SeparateAwayText) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
