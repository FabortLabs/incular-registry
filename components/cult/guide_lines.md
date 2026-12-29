# Guide lines

Lines down a page along which a light runs now and then.

```sh
cargo incular add cult/guide_lines
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::{cult::guide_lines::GuideLines, theme::Theme};
use incular::prelude::*;

fn page() -> Widget {
    let text = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(28.0);
        Text::new("Down the page").style(style).into()
    });
    Center::new(text).into()
}

pub fn preview() -> Widget {
    GuideLines::new(page()).into()
}
```

## Examples

### Colour

```rust
use crate::ui::{cult::guide_lines::GuideLines, theme::{Theme, hex}};
use incular::prelude::*;

fn page() -> Widget {
    let text = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(28.0);
        Text::new("Down the page").style(style).into()
    });
    Center::new(text).into()
}

pub fn color() -> Widget {
    let lines = GuideLines::new(page()).light(hex(0x0e_a5_e9)).columns(10);
    SizedBox::new().height(200.0).child(lines).into()
}
```

## ui/cult/guide_lines.rs

```rust
//! Lines down a page along which a light runs now and then.

use super::super::{
    drawing::{behind, fade},
    letters::position,
    motion::Looping,
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

/// Goes behind its child, and is as large.
#[derive(Clone)]
pub struct GuideLines {
    child: Widget,
    columns: u8,
    light: Option<Color>,
    period: Duration,
}

impl GuideLines {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            columns: 6,
            light: None,
            period: Duration::from_secs(6),
        }
    }

    /// Defaults to 6.
    #[must_use]
    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The colour of the light. The default is the text colour of the theme.
    #[must_use]
    pub fn light(mut self, light: Color) -> Self {
        self.light = Some(light);
        self
    }

    /// How long until the lights come again. Defaults to 6 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }
}

#[derive(PartialEq)]
struct Lines {
    columns: u8,
    line: Color,
    light: Color,
    phase: f32,
}

fn draw(lines: &Lines, canvas: &mut Canvas, size: Size) {
    /// How long a light is, and the share of the time that it takes to pass.
    const LENGTH: f32 = 90.0;
    const TRIP: f32 = 0.4;
    let step = size.width / f32::from(lines.columns);
    for index in 0..=lines.columns {
        let x = f32::from(index)
            .mul_add(step, -0.5)
            .clamp(0.0, size.width - 1.0);
        let whole = Rect::from_origin_size(Offset::new(x, 0.0), Size::new(1.0, size.height));
        canvas.draw_rect(whole, &Paint::new().color(lines.line));
        // Each has its own time, in no visible order.
        let late = position(usize::from(index) * 5 % 7) / 7.0;
        let along = (lines.phase - late).rem_euclid(1.0) / TRIP;
        if along >= 1.0 {
            continue;
        }
        let end = along.mul_add(size.height + LENGTH, 0.0);
        let from = (end - LENGTH).max(0.0);
        let light = Rect::from_origin_size(
            Offset::new(x, from),
            Size::new(1.0, end.min(size.height) - from),
        );
        let stops = [(0.0, 0.0), (0.8, 1.0), (1.0, 0.0)];
        let stops = stops.map(|(offset, light)| GradientStop {
            offset,
            color: fade(lines.light, light),
        });
        let brush = LinearGradient::new(
            Offset::new(0.0, end - LENGTH),
            Offset::new(0.0, end),
            GradientStops::new(stops.to_vec()),
        );
        if light.size.height > 0.0 {
            canvas.draw_rect(light, &Paint::new().brush(brush));
        }
    }
}

impl From<GuideLines> for Widget {
    fn from(value: GuideLines) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let (child, columns) = (value.child.clone(), value.columns);
            let light = value.light.unwrap_or(theme.foreground);
            Looping::new(value.period, move |phase| {
                let lines = Lines {
                    columns,
                    line: theme.border,
                    light,
                    phase,
                };
                behind(child.clone(), lines, draw)
            })
            .still(0.95)
            .into()
        })
        .into()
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
