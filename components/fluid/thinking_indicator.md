# Thinking indicator

A ring that turns into an endless loop and back, beside words that change.

```sh
cargo incular add fluid/thinking_indicator
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::fluid::thinking_indicator::ThinkingIndicator;
use incular::prelude::*;

pub fn preview() -> Widget {
    ThinkingIndicator::new(["Thinking", "Moonwalking", "Planning", "Refining"]).into()
}
```

## Examples

### Only words

```rust
use crate::ui::fluid::thinking_indicator::ThinkingIndicator;
use incular::prelude::*;

pub fn plain() -> Widget {
    ThinkingIndicator::new(["Looking it up", "Reading", "Comparing"])
        .plain()
        .into()
}
```

## ui/fluid/thinking_indicator.rs

```rust
//! A ring that turns into an endless loop and back, beside words that change.

use super::super::{
    drawing::{drawing, stroke},
    letters::shimmer,
    motion::{Looping, step},
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
    widgets::ExcludeSemantics,
};
use std::{rc::Rc, time::Duration};

/// A start and four curves, in a box of 24.
type Shape = [(f32, f32); 13];

const RING: Shape = [
    (12.0, 8.0),
    (14.21, 8.0),
    (16.0, 9.79),
    (16.0, 12.0),
    (16.0, 14.21),
    (14.21, 16.0),
    (12.0, 16.0),
    (9.79, 16.0),
    (8.0, 14.21),
    (8.0, 12.0),
    (8.0, 9.79),
    (9.79, 8.0),
    (12.0, 8.0),
];
const LOOP: Shape = [
    (12.0, 12.0),
    (14.0, 8.5),
    (19.0, 8.5),
    (19.0, 12.0),
    (19.0, 15.5),
    (14.0, 15.5),
    (12.0, 12.0),
    (10.0, 8.5),
    (5.0, 8.5),
    (5.0, 12.0),
    (5.0, 15.5),
    (10.0, 15.5),
    (12.0, 12.0),
];
/// The ring the other way round, so that the line keeps its direction.
const BACK: Shape = [
    (12.0, 16.0),
    (14.21, 16.0),
    (16.0, 14.21),
    (16.0, 12.0),
    (16.0, 9.79),
    (14.21, 8.0),
    (12.0, 8.0),
    (9.79, 8.0),
    (8.0, 9.79),
    (8.0, 12.0),
    (8.0, 14.21),
    (9.79, 16.0),
    (12.0, 16.0),
];

/// Shows while something is being thought about.
#[derive(Clone, Debug)]
pub struct ThinkingIndicator {
    words: Rc<[String]>,
    glyph: bool,
}

impl ThinkingIndicator {
    /// `words` take turns, four seconds each. Only the first is read out.
    #[must_use]
    pub fn new(words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            words: words.into_iter().map(Into::into).collect(),
            glyph: true,
        }
    }

    /// Only the words.
    #[must_use]
    pub const fn plain(mut self) -> Self {
        self.glyph = false;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (words, theme) = (self.words.clone(), *theme);
        let count = u32::try_from(words.len()).unwrap_or(1).max(1);
        let words = Looping::new(Duration::from_secs(4) * count, move |phase| {
            let (index, _) = step(phase, words.len());
            let word = words.get(index).cloned().unwrap_or_default();
            let style = Theme::label(theme.muted_foreground);
            shimmer(&word, &style, theme.foreground, Duration::from_secs(2))
        });
        let mut parts: Vec<Widget> = Vec::new();
        if self.glyph {
            let color = theme.foreground;
            let glyph = Looping::new(Duration::from_secs(6), move |phase| {
                drawing(
                    Size::new(22.0, 22.0),
                    (phase, color),
                    |value, canvas, size| {
                        draw(value.0, value.1, canvas, size);
                    },
                )
            });
            parts.push(glyph.into());
        }
        parts.push(words.into());
        let parts = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        Semantics::new(ExcludeSemantics::new(parts))
            .role(SemanticRole::Status)
            .label(self.words.first().cloned().unwrap_or_default())
            .container(true)
            .into()
    }
}

/// Ring, loop, ring the other way, loop, and the ring again.
fn draw(phase: f32, color: Color, canvas: &mut Canvas, size: Size) {
    const SHAPES: [&Shape; 5] = [&RING, &LOOP, &BACK, &LOOP, &RING];
    let (index, part) = step(phase, 4);
    // Each rests a moment before it changes.
    let part = Curve::EaseInOut.transform(part.mul_add(1.4, -0.2).clamp(0.0, 1.0));
    let (from, to) = (SHAPES[index], SHAPES[index + 1]);
    let at = |point: usize| {
        let ((x, y), (to_x, to_y)) = (from[point], to[point]);
        Offset::new(
            (to_x - x).mul_add(part, x) / 24.0 * size.width,
            (to_y - y).mul_add(part, y) / 24.0 * size.height,
        )
    };
    let mut path = PathBuilder::default();
    path.move_to(at(0));
    for curve in [1, 4, 7, 10] {
        path.cubic_to(at(curve), at(curve + 1), at(curve + 2));
    }
    canvas.draw_path(path.build().into(), &stroke(color, 1.6), FillRule::NonZero);
}

impl From<ThinkingIndicator> for Widget {
    fn from(value: ThinkingIndicator) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
