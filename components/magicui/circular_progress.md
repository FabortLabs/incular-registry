# Circular progress

A ring that fills to a percentage, with the number inside.

```sh
cargo incular add magicui/circular_progress
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::magicui::circular_progress::CircularProgress;
use incular::prelude::*;

pub fn preview() -> Widget {
    CircularProgress::new("Disk space used", 0.68).into()
}
```

## Examples

### Size and colour

```rust
use crate::ui::{magicui::circular_progress::CircularProgress, theme::hex};
use incular::prelude::*;

pub fn style() -> Widget {
    CircularProgress::new("Memory used", 0.25)
        .size(96.0)
        .color(hex(0x25_63_eb))
        .into()
}
```

## ui/magicui/circular_progress.rs

```rust
//! A ring that fills to a percentage, with the number inside.

use super::super::{
    drawing::{center, drawing, square, stroke},
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct CircularProgress {
    label: String,
    fraction: f32,
    size: f32,
    color: Option<Color>,
}

impl CircularProgress {
    /// `fraction` is clamped to 0 to 1; NaN counts as 0. `label` names the
    /// task for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, fraction: f32) -> Self {
        Self {
            label: label.into(),
            fraction: if fraction.is_nan() {
                0.0
            } else {
                fraction.clamp(0.0, 1.0)
            },
            size: 128.0,
            color: None,
        }
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colour of the filled part. The default is the primary colour.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let size = self.size;
        let colors = [self.color.unwrap_or(theme.primary), theme.muted];
        let style = TextStyle::new()
            .font_size(size * 0.18)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(theme.foreground);
        let ring = glide(
            0.0,
            self.fraction,
            Duration::from_secs(1),
            move |fraction| {
                Stack::new([
                    drawing(Size::new(size, size), Ring { fraction, colors }, draw),
                    Text::new(format!("{}", (fraction * 100.0).round()))
                        .style(style.clone())
                        .into(),
                ])
                .alignment(Alignment::CENTER)
                .into()
            },
        );
        let percent = f64::from((self.fraction * 100.0).round());
        Semantics::new(ExcludeSemantics::new(ring))
            .role(SemanticRole::ProgressBar)
            .label(self.label.clone())
            .value(format!("{percent}%"))
            .numeric_range(0.0, 100.0)
            .numeric_value(percent)
            .into()
    }
}

#[derive(PartialEq)]
struct Ring {
    fraction: f32,
    /// The filled part, then the rest.
    colors: [Color; 2],
}

fn draw(ring: &Ring, canvas: &mut Canvas, size: Size) {
    /// The part of the ring left open between the two arcs.
    const GAP: f32 = 0.05;
    let width = size.width / 10.0;
    let oval = square(center(size), (size.width - width) / 2.0);
    let mut arc = |from: f32, to: f32, color: Color| {
        canvas.draw_arc(
            oval,
            from.mul_add(TAU, -FRAC_PI_2),
            (to - from) * TAU,
            false,
            &stroke(color, width),
        );
    };
    let rest = ring.fraction + GAP;
    if ring.fraction <= 0.0 {
        arc(0.0, 1.0, ring.colors[1]);
    } else if rest < 1.0 - GAP {
        arc(rest, 1.0 - GAP, ring.colors[1]);
    }
    if ring.fraction > 0.0 {
        arc(0.0, ring.fraction, ring.colors[0]);
    }
}

impl From<CircularProgress> for Widget {
    fn from(value: CircularProgress) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
