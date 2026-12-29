# Gauge

A dial that shows where a value lies between two ends.

```sh
cargo incular add diceui/gauge
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::diceui::gauge::Gauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Gauge::new("Speed", 85.0, 0.0, 140.0).into()
}
```

## Examples

### Full circle

`angles` says where it starts and ends, clockwise from the top.

```rust
use crate::ui::diceui::gauge::Gauge;
use incular::prelude::*;

pub fn circle() -> Widget {
    Gauge::new("Battery", 62.0, 0.0, 100.0)
        .angles(0.0, 360.0)
        .into()
}
```

### Size and colour

```rust
use crate::ui::{diceui::gauge::Gauge, theme::hex};
use incular::prelude::*;

pub fn style() -> Widget {
    Gauge::new("Heat", 74.0, 0.0, 90.0)
        .size(160.0)
        .thickness(16.0)
        .color(hex(0xea_58_0c))
        .into()
}
```

## ui/diceui/gauge.rs

```rust
//! A dial that shows where a value lies between two ends.

use super::super::{
    drawing::{center, drawing, square, stroke},
    motion::glide,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{f32::consts::FRAC_PI_2, time::Duration};

#[derive(Clone, Debug)]
pub struct Gauge {
    label: String,
    value: f32,
    range: [f32; 2],
    angles: [f32; 2],
    size: f32,
    thickness: f32,
    color: Option<Color>,
}

impl Gauge {
    /// `value` is clamped to `min` to `max`.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f32, min: f32, max: f32) -> Self {
        let max = max.max(min);
        Self {
            label: label.into(),
            value: if value.is_nan() {
                min
            } else {
                value.max(min).min(max)
            },
            range: [min, max],
            angles: [-120.0, 120.0],
            size: 140.0,
            thickness: 10.0,
            color: None,
        }
    }

    /// Where the dial starts and ends, in degrees clockwise from the top.
    #[must_use]
    pub fn angles(mut self, start: f32, end: f32) -> Self {
        self.angles = [start, end];
        self
    }

    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// The colour of the filled part. The default is the primary colour.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let [min, max] = self.range;
        let share = if max > min {
            (self.value - min) / (max - min)
        } else {
            1.0
        };
        let (size, angles, thickness) = (self.size, self.angles, self.thickness);
        let colors = [self.color.unwrap_or(theme.primary), theme.muted];
        let dial = glide(0.0, share, Duration::from_millis(700), move |share| {
            let dial = Dial {
                share,
                angles,
                thickness,
                colors,
            };
            drawing(Size::new(size, size), dial, draw)
        });
        let text = Column::new([
            Text::new(format!("{}", self.value.round())).style(
                Theme::title(theme.foreground)
                    .font_size(size * 0.2)
                    .line_height_multiplier(1.1),
            ),
            Text::new(self.label.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let gauge = Stack::new([dial, text.into()]).alignment(Alignment::CENTER);
        Semantics::new(ExcludeSemantics::new(gauge))
            .role(SemanticRole::Meter)
            .label(self.label.clone())
            .value(self.value.to_string())
            .numeric_range(min.into(), max.into())
            .numeric_value(self.value.into())
            .into()
    }
}

#[derive(PartialEq)]
struct Dial {
    share: f32,
    angles: [f32; 2],
    thickness: f32,
    /// The filled part, then the rest.
    colors: [Color; 2],
}

fn draw(dial: &Dial, canvas: &mut Canvas, size: Size) {
    let [start, end] = dial.angles;
    let oval = square(center(size), (size.width - dial.thickness) / 2.0);
    let mut arc = |share: f32, color: Color| {
        canvas.draw_arc(
            oval,
            start.to_radians() - FRAC_PI_2,
            (end - start).to_radians() * share,
            false,
            &stroke(color, dial.thickness),
        );
    };
    arc(1.0, dial.colors[1]);
    if dial.share > 0.0 {
        arc(dial.share, dial.colors[0]);
    }
}

impl From<Gauge> for Widget {
    fn from(value: Gauge) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
